use std::{
    fs::{File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

use goblin::elf::Elf;

use crate::error::ArkElfError;

pub struct Il2CppSoFixer {
    ori_il2cpp: PathBuf,
    dumped_elf: PathBuf,
    save_file: PathBuf,
}

impl Il2CppSoFixer {
    pub fn new(ori_il2cpp: &Path, dumped_elf: &Path, save_file: &Path) -> Self {
        tracing::debug!(
            "Creating Il2CppSoFixer, ori_il2cpp: {}, dumped_elf: {}, save_file: {}",
            ori_il2cpp.display(),
            dumped_elf.display(),
            save_file.display()
        );
        Self {
            ori_il2cpp: ori_il2cpp.to_path_buf(),
            dumped_elf: dumped_elf.to_path_buf(),
            save_file: save_file.to_path_buf(),
        }
    }

    pub fn fix_so(&self) -> Result<(), ArkElfError> {
        let buffer = std::fs::read(&self.ori_il2cpp)?;
        let elf = Elf::parse(&buffer)?;

        let last_section_idx = self.find_last_target_section(&elf).ok_or_else(|| {
            tracing::error!(".text .il2cpp .rodata section not found");
            std::io::Error::new(std::io::ErrorKind::NotFound, "Target section not found")
        })?;

        let next_section = elf
            .section_headers
            .get(last_section_idx + 1)
            .ok_or_else(|| {
                tracing::error!("No section found after .text/.il2cpp/.rodata");
                std::io::Error::new(std::io::ErrorKind::NotFound, "Next section not found")
            })?;

        let end_addr = next_section.sh_addr + next_section.sh_size;

        let mut file = File::open(&self.ori_il2cpp)?;
        file.seek(SeekFrom::Start(end_addr))?;
        let mut data = Vec::new();
        file.read_to_end(&mut data)?;

        let mut before_data = std::fs::read(&self.dumped_elf)?;
        before_data.truncate(end_addr as usize);

        let mut output_file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&self.save_file)?;
        output_file.write_all(&before_data)?;
        output_file.write_all(&data)?;

        tracing::info!("Successfully overwritten ELF file");

        Ok(())
    }

    fn find_last_target_section(&self, elf: &Elf) -> Option<usize> {
        elf.section_headers
            .iter()
            .enumerate()
            .rev()
            .find(|(_, sh)| {
                elf.shdr_strtab
                    .get_at(sh.sh_name)
                    .map(|name| matches!(name, ".text" | ".il2cpp" | ".rodata"))
                    .unwrap_or(false)
            })
            .map(|(idx, _)| idx)
    }
}

#[cfg(test)]
mod tests {
    struct Utf16Str<'a>(&'a [u16]);

    impl<'a> Utf16Str<'a> {
        fn from_bytes_le(bytes: &'a [u8]) -> Self {
            let len_u16 = bytes
                .chunks_exact(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .take_while(|&v| v != 0)
                .count();

            let ptr = bytes.as_ptr() as *const u16;
            let slice = unsafe { std::slice::from_raw_parts(ptr, len_u16) };

            Self(slice)
        }

        fn to_string(&self) -> String {
            String::from_utf16_lossy(self.0)
        }
    }

    #[test]
    fn load2() {
        let target_file = test_utils::workspace_test_file("GameAssembly.dll");
        let data = std::fs::read(&target_file).unwrap();
        let pe = goblin::pe::PE::parse(&data).unwrap();

        let rsrc_sections: Vec<_> = pe
            .sections
            .iter()
            .filter(|s| {
                s.name()
                    .map(|name| name.starts_with(".rsrc"))
                    .unwrap_or(false)
            })
            .collect();

        let resources = pe.resource_data.as_ref().unwrap();
        let mut target_section = None;

        for entry in resources.entries().filter_map(Result::ok) {
            if !entry.name_is_string() {
                continue;
            }

            let name_offset = entry.name_offset() as usize;
            for rsrc in rsrc_sections.iter() {
                let file_off = rsrc.pointer_to_raw_data as usize + name_offset;
                let len =
                    u16::from_le_bytes(data[file_off..file_off + 2].try_into().unwrap()) as usize;
                let str_start = file_off + 2;
                let str_end = str_start + len * 2;
                let utf16 = Utf16Str::from_bytes_le(&data[str_start..str_end]);
                let name = utf16.to_string();

                if name != "CFG" {
                    continue;
                }

                // Calculate data offset
                // +2 for length field, +len*2 for string bytes, +4 for padding
                let data_off = name_offset + 2 + len * 2 + 4;

                target_section = Some((rsrc, data_off));
            }
        }
        assert!(target_section.is_some(), "CFG resource not found");

        let (rsrc, data_off) = target_section.unwrap();
        let start = rsrc.pointer_to_raw_data as usize + data_off;
        let end = rsrc.pointer_to_raw_data as usize + rsrc.size_of_raw_data as usize;

        let slice = &data[start..end];

        let trimmed_len = slice
            .iter()
            .rposition(|&b| b != 0)
            .map(|i| i + 1)
            .unwrap_or(0);

        let cfg_data = &slice[..trimmed_len];
        std::fs::write("cfg_resource_dump.bin", cfg_data).unwrap();

        const KEY: [u8; 16] = [b'E', b'8', b'F', b'F', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let decrypted = crate::xxtea::decrypt(cfg_data, &KEY);
        std::fs::write("cfg_resource_decrypted.bin", &decrypted).unwrap();
    }
}
