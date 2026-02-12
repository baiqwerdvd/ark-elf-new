use std::{
    fs::{self, File, OpenOptions},
    io::{self, BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};

use goblin::elf::{Elf, header::et_to_str};

use crate::error::ArkElfError;

const METADATA_MAGIC: &[u8] = &[0xAF, 0x1B, 0xB1, 0xFA];
const METADATA_VERSION: u8 = 0x1D;
const ELF_MAGIC: &[u8] = &[0x7F, b'E', b'L', b'F'];
const GLOBAL_METADATA_NAME: &str = "global-metadata.dat";
const IL2CPP_SO_NAME: &str = "libil2cpp.so";
const SUPPORTED_ABIS: [&str; 5] = ["arm64-v8a", "armeabi-v7a", "x86", "x86_64", "arm64"];

#[derive(PartialEq)]
enum MemoryType {
    Metadata,
    Elf,
    Other,
}

impl std::fmt::Display for MemoryType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            MemoryType::Metadata => write!(f, "dat"),
            MemoryType::Elf => write!(f, "so"),
            MemoryType::Other => write!(f, "bin"),
        }
    }
}

#[derive(Debug, Clone)]
struct MemoryMap {
    range: String,
    offset: u64,
    end: u64,
    mem_indicator: String,
    mem_path: String,
    mem_name: String,
}

impl MemoryMap {
    fn from_line(line: &str) -> Option<Self> {
        let mut parts = line.split_whitespace();

        let range = parts.next()?;
        let _ = parts.next()?; // Skip permissions
        let _ = parts.next()?; // Skip offset
        let mem_indicator_1 = parts.next()?;
        let mem_indicator_2 = parts.next()?;
        let mem_indicator = format!("{},{}", mem_indicator_1, mem_indicator_2);

        let mem_path = parts.next().unwrap_or("").to_string();
        let mem_name = Path::new(&mem_path)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("")
            .to_string();

        let (offset, end) = Self::parse_range(range)?;

        Some(Self {
            range: range.to_string(),
            offset,
            end,
            mem_indicator,
            mem_path,
            mem_name,
        })
    }

    fn parse_range(range: &str) -> Option<(u64, u64)> {
        let mut parts = range.split('-');
        let start_str = parts.next()?;
        let end_str = parts.next()?;

        let offset = u64::from_str_radix(start_str, 16).ok()?;
        let end = u64::from_str_radix(end_str, 16).ok()?;

        Some((offset, end))
    }
}

pub struct MemDumper {
    package: String,
    output_dir: PathBuf,
    pid: Option<u32>,
    cpu_abilist: Option<String>,
    sys_pagesize: Option<u64>,
    user: Option<String>,

    pub original_il2cpp: PathBuf,
}

impl MemDumper {
    pub fn new(package: &str, output_dir: &Path) -> Self {
        if !output_dir.exists() {
            fs::create_dir_all(output_dir).unwrap();
        }

        Self {
            package: package.to_string(),
            output_dir: output_dir.to_path_buf(),
            pid: None,
            cpu_abilist: None,
            sys_pagesize: None,
            user: None,

            original_il2cpp: PathBuf::new(),
        }
    }

    pub fn prepare_dump(&mut self) -> Result<(), ArkElfError> {
        tracing::info!(
            "Preparing to copy original libil2cpp.so from package: {}",
            self.package
        );

        // Get current user if not already set
        if self.user.is_none() {
            self.user = Some(Self::get_current_user()?);
        }

        // Get PID to read the actual loaded libraries, retry up to 3 times
        if self.pid.is_none() {
            for _ in 0..3 {
                match Self::get_pid(&self.package, self.user.as_ref().unwrap()) {
                    Ok(p) => {
                        self.pid = Some(p);
                        break;
                    }
                    Err(e) => {
                        tracing::warn!("Failed to get PID, attempting auto-start: {}", e);
                        Self::start_target_package(&self.package)?;
                        std::thread::sleep(Duration::from_secs(5));
                    }
                }
            }
            if self.pid.is_none() {
                // Final attempt after retries
                self.pid = Some(Self::get_pid(&self.package, self.user.as_ref().unwrap())?);
            }
        }

        let pid = self.pid.unwrap();
        let maps_file = Self::read_maps_file(pid)?;

        // Find the actual loaded libil2cpp.so path from memory maps
        let libil2cpp_maps = Self::filter_memory_maps(&maps_file, |line| {
            line.contains(IL2CPP_SO_NAME) && !line.contains("(deleted)")
        })?;

        if libil2cpp_maps.is_empty() {
            return Err(ArkElfError::ProcessNotFound(
                "libil2cpp.so not found in memory maps".to_string(),
            ));
        }

        // Use the first found libil2cpp.so mapping
        let libil2cpp_map = &libil2cpp_maps[0];
        let source_path = &libil2cpp_map.mem_path;

        tracing::debug!("Found libil2cpp.so in memory at: {}", source_path);

        // Check if the source file exists and is accessible
        self.prepare_apk_lib()?;

        Ok(())
    }

    fn prepare_apk_lib(&mut self) -> Result<(), ArkElfError> {
        tracing::info!("Starting APK extraction method");

        let base_apk_output = Command::new("pm").arg("path").arg(&self.package).output()?;

        tracing::debug!(
            "pm path output: {}",
            String::from_utf8(base_apk_output.stdout.clone())?.trim()
        );

        if !base_apk_output.status.success() {
            return Err(ArkElfError::PmCommandError(String::from_utf8(
                base_apk_output.stderr,
            )?));
        }

        let base_apk_path = String::from_utf8(base_apk_output.stdout)?
            .trim()
            .trim_start_matches("package:")
            .replace("/base.apk", "");

        let base_lib_path = Path::new(&base_apk_path).join("lib");
        tracing::debug!("Base APK path: {}", base_apk_path);

        // Get CPU ABI list to prioritize the right architecture
        let cpu_abilist = if self.cpu_abilist.is_none() {
            Self::get_cpu_abilist()?
        } else {
            self.cpu_abilist.clone().unwrap()
        };

        let preferred_abis: Vec<&str> = cpu_abilist.split(',').collect();

        // Try preferred ABIs first, then fall back to any supported ABI
        let mut abis: Vec<&str> = preferred_abis.to_vec();
        for abi in SUPPORTED_ABIS.iter() {
            if !abis.contains(abi) {
                abis.push(abi);
            }
        }

        let mut found = false;
        for abi in abis {
            let file_path = base_lib_path.join(abi).join(IL2CPP_SO_NAME);
            tracing::debug!("Checking libil2cpp.so path: {}", file_path.display());

            if file_path.exists() {
                tracing::info!("Found libil2cpp.so at {}", file_path.display(),);
                found = true;
                self.original_il2cpp = file_path;
                break;
            }
        }

        if !found {
            return Err(ArkElfError::ProcessNotFound(
                "libil2cpp.so not found in any supported ABI directory".to_string(),
            ));
        }

        Ok(())
    }

    pub fn dump_memory(
        &mut self,
        auto_start: bool,
        override_metadata_version: Option<u8>,
    ) -> Result<(PathBuf, PathBuf), ArkElfError> {
        tracing::info!("Starting dump process...");
        tracing::info!("Target package: {}", self.package);
        tracing::info!("Output directory: {}", self.output_dir.display());

        let tmp = self.output_dir.join("tmp");

        // Initialize process information
        self.initialize_process(auto_start)?;

        let pid = self.pid.unwrap();
        let cpu_abilist = self.cpu_abilist.as_ref().unwrap();
        let sys_pagesize = self.sys_pagesize.unwrap();

        tracing::debug!("Target PID: {}", pid);
        tracing::debug!("CPU ABIs: {}", cpu_abilist);
        tracing::debug!("System page size: {}", sys_pagesize);

        let hex_pagesize = u64::from_str_radix(&format!("{:x}", sys_pagesize), 16)?;
        let maps_file = self.reading_maps_file(auto_start)?;

        // save maps_file for debugging
        let maps_debug_path = self.output_dir.join("maps_debug.txt");
        {
            fs::copy(format!("/proc/{}/maps", pid), &maps_debug_path)?;
            tracing::info!(
                "Saved maps file for debugging at {}",
                maps_debug_path.display()
            );
        }

        let targets = Self::build_target_list(cpu_abilist);

        let mut mem_maps = Self::filter_memory_maps(&maps_file, |line| {
            targets.iter().any(|target| line.contains(target))
        })?;

        let mut metadata_offset = 0;
        let mut last_file = PathBuf::new();
        let mut global_metadata_path = PathBuf::new();
        let mut last_end = 0;
        let mut metadata_sanity_matched = false;
        let mut metadata_version_validated = false;

        for memory in &mut mem_maps {
            // Skip deleted mappings
            if memory.range.contains("(deleted)") {
                continue;
            }

            let mut file_ext = MemoryType::Other;

            if memory.mem_name == "zero" {
                memory.mem_name = GLOBAL_METADATA_NAME.to_string();
            }

            // Try to read first 4 bytes for magic
            let mut magic = [0u8; 4];
            if let Err(e) = Self::read_process_memory(pid, memory.offset, &mut magic) {
                tracing::warn!(
                    "read_process_memory failed at {:#x}: {}; skipping mapping",
                    memory.offset,
                    e
                );
                continue;
            }

            if memory.mem_name == GLOBAL_METADATA_NAME {
                tracing::debug!("memory: {:#?}", memory);
                metadata_sanity_matched = magic == METADATA_MAGIC;

                // Read next 4 bytes as version (little endian u32)
                let mut version_bytes = [0u8; 4];
                if let Err(e) =
                    Self::read_process_memory(pid, memory.offset + 4, &mut version_bytes)
                {
                    tracing::warn!(
                        "failed to read metadata version at {:#x}: {}, treating as raw",
                        memory.offset + 4,
                        e
                    );
                } else {
                    let metadata_version = u32::from_le_bytes(version_bytes);
                    tracing::debug!("Il2Cpp metadata version: {}", metadata_version);
                    metadata_version_validated = metadata_version < 100;

                    if metadata_version_validated {
                        file_ext = MemoryType::Metadata;
                        if metadata_sanity_matched {
                            tracing::info!(
                                "Il2Cpp metadata version {} was found at {:#x}, starting dump...",
                                metadata_version,
                                memory.offset
                            );
                        } else {
                            tracing::info!(
                                "Il2Cpp metadata version {} at offset {:#x}, sanity mismatch, trying to dump...",
                                metadata_version,
                                memory.offset
                            );
                        }
                    } else {
                        if memory.mem_path == "/dev/zero" {
                            memory.mem_name = "zero".to_string();
                        }
                        tracing::info!(
                            "Illegal version of Il2Cpp ({}) at offset {:#x}, trying to dump as binary file...",
                            metadata_version,
                            memory.offset
                        );
                    }
                }
            } else if magic == ELF_MAGIC {
                file_ext = MemoryType::Elf;

                let mut elf_header = [0; 64];
                Self::read_process_memory(pid, memory.offset, &mut elf_header)?;

                let header = Elf::parse_header(&elf_header)?;
                let ei_class = match header.e_ident[4] {
                    1 => "32",
                    2 => "64",
                    _ => "None",
                };
                let ei_data = match header.e_ident[5] {
                    1 => "LSB",
                    2 => "MSB",
                    _ => "None",
                };

                tracing::info!(
                    "ELF {}-Bit {} ({}) was found at {:#x}, starting dump...",
                    ei_class,
                    et_to_str(header.e_type),
                    ei_data,
                    memory.offset
                );
            }

            let base_name = format!("{:#x}_{}_{}", memory.offset, self.package, memory.mem_name);

            let file_out = match file_ext {
                MemoryType::Metadata => {
                    format!("{}/{}", self.output_dir.display(), base_name)
                }
                MemoryType::Elf if memory.mem_name == IL2CPP_SO_NAME => {
                    format!("{}/{}", self.output_dir.display(), base_name)
                }
                _ => format!("{}/{}.{}", self.output_dir.display(), base_name, file_ext),
            };
            let file_out = PathBuf::from(file_out);

            if metadata_offset != 0 && (metadata_offset < memory.offset) {
                tracing::info!(
                    "Dumping [{}] {}... <- This might be the correct libil2cpp.so",
                    memory.mem_name,
                    memory.range
                );
                metadata_offset = 0;
            } else if memory.mem_path == "/dev/zero" && memory.mem_name == GLOBAL_METADATA_NAME {
                tracing::info!(
                    "Dumping [{}] {}... <- This metadata might be the decrypted",
                    memory.mem_name,
                    memory.range
                );
            } else {
                tracing::info!("Dumping [{}] {}...", memory.mem_name, memory.range);
            }

            Self::dd(
                &pid,
                sys_pagesize,
                memory.offset / hex_pagesize,
                (memory.end - memory.offset) / hex_pagesize,
                &file_out,
            )?;

            if memory.mem_name == GLOBAL_METADATA_NAME {
                if !metadata_sanity_matched && metadata_version_validated {
                    tracing::info!("Trying to fix metadata sanity...");
                    let version = override_metadata_version.unwrap_or(METADATA_VERSION);
                    let mut metadata_header = [0u8; 5];
                    metadata_header[..4].copy_from_slice(METADATA_MAGIC);
                    metadata_header[4] = version;
                    if override_metadata_version.is_some() {
                        tracing::info!("Overriding metadata version to {}", version);
                    } else {
                        tracing::info!("Setting metadata version to default {}", version);
                    }

                    let mut output_file = OpenOptions::new().write(true).open(&file_out)?;
                    output_file.seek(SeekFrom::Start(0))?;
                    output_file.write_all(&metadata_header)?;
                    tracing::info!(
                        "Overwriting global-metadata header to {:x?}",
                        metadata_header
                    );
                }
                global_metadata_path = file_out.clone();
                metadata_offset = memory.offset;
                continue;
            }

            // Try find anon .bss region adjacent to this mapping
            let anon_bss = Self::filter_memory_maps(&maps_file, |line| {
                line.contains("[anon:.bss]") && line.contains(&format!("{}-", memory.end))
            })?;

            if !anon_bss.is_empty() {
                let tmp_memory = &anon_bss[0];
                tracing::info!("Adding [anonymous:.bss] {}...", tmp_memory.offset);

                Self::dd(
                    &pid,
                    sys_pagesize,
                    last_end / hex_pagesize,
                    (memory.end - memory.offset) / hex_pagesize,
                    &tmp,
                )?;
                Self::append_file(&tmp, &file_out)?;
            }

            if file_ext == MemoryType::Elf {
                last_file = file_out.clone();
            } else if !last_file.as_os_str().is_empty() {
                tracing::info!("Merging memory...");
                let mut skip_merge = false;
                if last_end != memory.offset {
                    let gap_block = (memory.offset - last_end) / hex_pagesize;
                    tracing::info!("Gap blocks: {}", gap_block);

                    if gap_block >= sys_pagesize * 2 {
                        tracing::info!("Gap blocks {} is too large, skipping merge...", gap_block);
                        skip_merge = true;
                        last_file = file_out.clone();

                        tracing::info!("Patching last dump...");
                        let mem = Self::filter_memory_maps(&maps_file, |line| {
                            line.contains(&format!("{}-", last_end))
                        })?;

                        if let Some(tmp_memory) = mem.first() {
                            if tmp_memory.mem_indicator != memory.mem_indicator
                                && tmp_memory.mem_indicator != "00:00,0"
                            {
                                tracing::info!(
                                    "Inconsistent memory files found, skipping patch..."
                                );
                            } else {
                                let gap_block = (tmp_memory.offset - last_end) / hex_pagesize;
                                if gap_block > sys_pagesize * 2 {
                                    tracing::info!(
                                        "Next region {} blocks is too large, skipping patch...",
                                        gap_block
                                    );
                                } else {
                                    tracing::info!("Adding {} blocks...", gap_block);
                                    Self::dd(
                                        &pid,
                                        sys_pagesize,
                                        last_end / hex_pagesize,
                                        gap_block,
                                        &tmp,
                                    )?;
                                    Self::append_file(&tmp, &last_file)?;
                                }
                            }
                        }
                    } else {
                        tracing::info!("Adding {} gap blocks...", gap_block);
                        Self::dd(&pid, sys_pagesize, last_end / hex_pagesize, gap_block, &tmp)?;
                        Self::append_file(&tmp, &last_file)?;
                    }
                };

                if !skip_merge {
                    tracing::info!("Merging {}...", file_out.display());
                    Self::append_file(&file_out, &last_file)?;
                    fs::remove_file(&file_out)?;
                }
            } else {
                tracing::info!(
                    "No ELF header found, but nothing to merge. Treating as a raw dump..."
                );
                last_file = file_out.clone();
            }

            last_end = memory.end;

            // Check if tmp file exists
            if Path::new(&tmp).exists() {
                fs::remove_file(&tmp)?;
            }
        }

        tracing::info!("Dump process completed");
        Ok((last_file, global_metadata_path))
    }

    fn initialize_process(&mut self, auto_start: bool) -> Result<(), ArkElfError> {
        if self.user.is_none() {
            self.user = Some(Self::get_current_user()?);
        }

        if self.cpu_abilist.is_none() {
            self.cpu_abilist = Some(Self::get_cpu_abilist()?);
        }

        if self.sys_pagesize.is_none() {
            self.sys_pagesize = Some(Self::get_sys_pagesize()?);
        }

        let user = self.user.as_ref().unwrap();
        let pid_result = Self::get_pid(&self.package, user);

        self.pid = match pid_result {
            Ok(p) => Some(p),
            Err(_) if auto_start => {
                Self::start_target_package(&self.package)?;
                std::thread::sleep(Duration::from_secs(5));
                Some(Self::get_pid(&self.package, user)?)
            }
            Err(e) => {
                tracing::error!("Failed to get PID for {}: {}", self.package, e);
                return Err(e);
            }
        };

        Ok(())
    }

    fn reading_maps_file(&self, auto_start: bool) -> Result<File, ArkElfError> {
        let pid = self.pid.unwrap();
        let user = self.user.as_ref().unwrap();

        match Self::read_maps_file(pid) {
            Ok(content) => Ok(content),
            Err(e) if auto_start => {
                tracing::warn!("Failed to read maps, attempting auto-start: {}", e);
                Self::start_target_package(&self.package)?;
                std::thread::sleep(Duration::from_secs(5));
                let new_pid = Self::get_pid(&self.package, user)?;
                Self::read_maps_file(new_pid)
            }
            Err(e) => {
                tracing::error!("Critical error reading maps: {}", e);
                Err(e)
            }
        }
    }

    fn build_target_list(cpu_abilist: &str) -> Vec<String> {
        let mut targets = vec![
            "/dev/zero".to_string(),
            GLOBAL_METADATA_NAME.to_string(),
            IL2CPP_SO_NAME.to_string(),
            "libunity.so".to_string(),
        ];

        targets.extend(
            cpu_abilist
                .split(',')
                .map(|abi| format!("split_config.{}.apk", abi.replace("-", "_"))),
        );

        targets
    }

    fn read_process_memory(pid: u32, offset: u64, buffer: &mut [u8]) -> io::Result<()> {
        let path = format!("/proc/{}/mem", pid);
        let mut file = File::open(path)?;
        file.seek(SeekFrom::Start(offset))?;
        file.read_exact(buffer)?;
        Ok(())
    }

    #[inline]
    fn get_pid(package: &str, user: &str) -> Result<u32, ArkElfError> {
        let output = Command::new("sh")
            .arg("-c")
            .arg("ps -ef")
            .stdout(Stdio::piped())
            .output()
            .map_err(|_| ArkElfError::GetPidError)?;

        let output_str = String::from_utf8_lossy(&output.stdout);

        tracing::debug!("get_pid ps -ef output:\n{}", output_str);
        tracing::debug!("Searching for package: {}, user: {}", package, user);

        let user_prefix = format!("u{}", user);

        let pid = output_str
            .lines()
            .filter(|line| line.contains(package) && line.contains(&user_prefix))
            .filter(|line| !line.contains("grep"))
            .filter_map(|line| line.split_whitespace().nth(1))
            .find_map(|s| s.parse::<u32>().ok())
            .ok_or_else(|| ArkElfError::ProcessNotFound(package.to_string()));

        tracing::debug!("get_pid result: {:?}", pid);
        pid
    }

    #[inline]
    fn start_target_package(package: &str) -> Result<(), ArkElfError> {
        let status = Command::new("monkey")
            .args(["-p", package, "-c", "android.intent.category.LAUNCHER", "1"])
            .status()?;

        if !status.success() {
            tracing::error!("Failed to start target package: {}", package);
            std::process::exit(1);
        }

        tracing::debug!(
            "Command executed: monkey -p {} -c android.intent.category.LAUNCHER 1",
            package
        );

        std::thread::sleep(Duration::from_secs(1));

        Ok(())
    }

    #[inline]
    fn get_current_user() -> Result<String, ArkElfError> {
        let output = Command::new("am")
            .arg("get-current-user")
            .stdout(Stdio::piped())
            .output()?;

        let user = String::from_utf8(output.stdout)?.trim().to_string();
        Ok(user)
    }

    #[inline]
    fn read_maps_file(pid: u32) -> Result<File, ArkElfError> {
        Ok(File::open(format!("/proc/{}/maps", pid))?)
    }

    #[inline]
    fn filter_memory_maps<F>(maps_file: &File, filter: F) -> Result<Vec<MemoryMap>, ArkElfError>
    where
        F: Fn(&str) -> bool,
    {
        let reader = BufReader::new(maps_file);
        let mem_maps: Vec<MemoryMap> = reader
            .lines()
            .map_while(std::result::Result::ok)
            .filter(|line| filter(line))
            .filter_map(|line| MemoryMap::from_line(&line))
            .collect();
        Ok(mem_maps)
    }

    #[inline]
    fn get_cpu_abilist() -> Result<String, ArkElfError> {
        let output = Command::new("getprop")
            .arg("ro.product.cpu.abilist")
            .stdout(Stdio::piped())
            .output()?;
        Ok(String::from_utf8(output.stdout)?.trim().to_string())
    }

    #[inline]
    #[cfg(not(windows))]
    fn get_sys_pagesize() -> Result<u64, ArkElfError> {
        Ok(unsafe { libc::sysconf(libc::_SC_PAGESIZE) as u64 })
    }

    #[inline]
    #[cfg(windows)]
    fn get_sys_pagesize() -> Result<u64, ArkElfError> {
        unreachable!()
    }

    #[inline]
    fn append_file(input_file: &PathBuf, output_file: &PathBuf) -> Result<(), ArkElfError> {
        let mut input = File::open(input_file)?;
        let mut output = OpenOptions::new().append(true).open(output_file)?;

        let mut reader = BufReader::new(&mut input);
        let mut writer = BufWriter::new(&mut output);
        let mut buffer = [0u8; 8 * 1024];
        loop {
            let n = reader.read(&mut buffer)?;
            if n == 0 {
                break;
            }
            writer.write_all(&buffer[..n])?;
        }
        writer.flush()?;
        Ok(())
    }

    #[inline]
    fn dd(pid: &u32, bs: u64, skip: u64, count: u64, output: &Path) -> Result<(), ArkElfError> {
        let output = Command::new("dd")
            .args([
                format!("if=/proc/{}/mem", pid).as_str(),
                format!("bs={}", bs).as_str(),
                format!("skip={}", skip).as_str(),
                format!("count={}", count).as_str(),
                format!("of={}", output.display()).as_str(),
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output()?;

        if !output.status.success() {
            tracing::warn!(
                "Failed to dump memory: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
        Ok(())
    }
}
