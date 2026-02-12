use std::{
    fs::File,
    path::{Path, PathBuf},
};

use clap::Parser;
use git_testament::{git_testament, render_testament};
use il2cpp::Il2CppBinary;
use il2cpp_rebuilder::{GlobalMetadataDumper, Il2CppSoFixer, MemDumper, MetadataStringDecryptor};
use qcos::{client::Client, objects::mime, request::ErrNo};
use std::ffi::OsStr;
use tar::Builder;
use zstd::Encoder;

git_testament!(TESTAMENT);

const DEFAULT_PACKAGE: &str = "com.hypergryph.arknights";

#[derive(Parser, Debug)]
#[command(
    name = "ark-elf",
    author,
    version,
    about = "IL2CPP dumping & fixing toolkit"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    #[arg(short, long, help = "Print debug information", default_value_t = false)]
    pub debug: bool,
}

#[derive(clap::Subcommand, Debug)]
pub enum Commands {
    /// Dump and fix libil2cpp.so/global-metadata.dat from a running app
    DumpAndFix(DumpAndFixCmd),

    /// Only fix dumped libil2cpp.so
    ACELikeSoFix(ACELikeSoFixCmd),

    /// Extract global-metadata.dat from GameAssembly.dll
    MetadataFromGameAssembly(MetadataFromGameAssemblyCmd),

    /// Decrypt global-metadata.dat String literals
    DecryptMetadataStrings(DecryptMetadataStringsCmd),
}

#[derive(Parser, Debug)]
pub struct DumpAndFixCmd {
    #[arg(
        short,
        long,
        help = "Target package name.",
        default_value_t = DEFAULT_PACKAGE.to_string()
    )]
    package: String,

    #[arg(
        short,
        long,
        help = "Auto launch the target app.",
        default_value_t = true
    )]
    auto_launch: bool,

    #[arg(
        short,
        long,
        help = "Check if the dumped file is correct. Will do basic il2cpp and global-metadata checks.",
        default_value_t = false
    )]
    check: bool,

    #[arg(long, help = "Metadata version to use.")]
    metadata_version: Option<u8>,

    #[arg(short, long, help = "Output file. Default: <ORIGIN>.fixed.so")]
    save: Option<PathBuf>,

    #[arg(
        long,
        help = "Compress the output file with zstd.",
        default_value_t = false
    )]
    compress: bool,

    #[arg(
        long,
        help = "Compress file to target output path. Default: <OUTPUT_DIR>/pack.tar.zst",
        default_value = None
    )]
    compress_output_path: Option<PathBuf>,

    #[arg(
        long,
        help = "Compress level (1-22). Higher means better compression but slower. Default: 3",
        default_value_t = 3,
        value_parser = clap::value_parser!(i32).range(1..=22)
    )]
    compress_level: i32,

    #[command(flatten)]
    cos: CosConfig,
}

#[derive(Debug, clap::Parser)]
#[command(next_help_heading = "qcos configuration")]
pub struct CosConfig {
    #[arg(
        long = "cos.enabled",
        env = "COS_ENABLED",
        value_name = "BOOL",
        num_args(0..=1),
        action=clap::ArgAction::Set,
        default_missing_value = "false",
        default_value_t = false
    )]
    enabled: bool,
    #[clap(
        long = "cos.secret_id",
        env = "COS_SECRET_ID",
        help = "qcos secret id",
        default_value = ""
    )]
    secret_id: String,
    #[clap(
        long = "cos.secret_key",
        env = "COS_SECRET_KEY",
        help = "qcos secret key",
        default_value = ""
    )]
    secret_key: String,
    #[clap(
        long = "cos.region",
        env = "COS_REGION",
        help = "qcos region",
        default_value = "ap-shanghai"
    )]
    region: String,
    #[clap(
        long = "cos.bucket",
        env = "COS_BUCKET",
        help = "qcos bucket name",
        default_value = ""
    )]
    bucket: String,
}

#[derive(Parser, Debug)]
pub struct ACELikeSoFixCmd {
    #[arg(short, long, help = "Original libil2cpp.so path.")]
    original: PathBuf,

    #[arg(short, long, help = "Dumped libil2cpp.so path.")]
    dumped: PathBuf,

    #[arg(short, long, help = "Output fixed libil2cpp.so path.")]
    output: PathBuf,
}

#[derive(Parser, Debug)]
pub struct MetadataFromGameAssemblyCmd {
    #[arg(short, long, help = "Path to GameAssembly.dll")]
    pub input: PathBuf,

    #[arg(
        short,
        long,
        default_value = "./global-metadata.dat",
        help = "Output path for global-metadata.dat. Default: ./global-metadata.dat"
    )]
    pub output: PathBuf,

    #[arg(
        short,
        long,
        help = "Check if the extracted metadata is valid after dumping.",
        default_value_t = true
    )]
    pub check: bool,
}

#[derive(Parser, Debug)]
pub struct DecryptMetadataStringsCmd {
    #[arg(short, long, help = "Path to global-metadata.dat")]
    pub input: PathBuf,

    #[arg(
        short,
        long,
        help = "Enable debug mode to print some decrypted strings.",
        default_value_t = false
    )]
    pub debug: bool,
}

fn pack_files_tar_zst<P: AsRef<Path>>(
    output_path: P,
    files: &[&Path],
    compress_level: i32,
) -> eyre::Result<()> {
    tracing::info!("Packing files into: {}", output_path.as_ref().display());
    tracing::debug!(?files, "Files to pack");

    let tar_zst = File::create(output_path)?;
    let mut enc = Encoder::new(tar_zst, compress_level)?;
    let mut tar = Builder::new(&mut enc);

    for &path in files {
        let rel = match path.file_name() {
            Some(name) => match name.to_str() {
                Some("libil2cpp.so") => OsStr::new("libil2cpp.original.so"),
                Some("libil2cpp.fixed.so") => OsStr::new("libil2cpp.fixed.so"),

                // 0x723232af4000_com.hypergryph.arknights_global-metadata.dat
                Some(name) if name.ends_with("global-metadata.dat") => {
                    OsStr::new("global-metadata.dat")
                }
                Some(name) => OsStr::new(name),
                None => OsStr::new("UNKNOWN"),
            },
            None => OsStr::new("UNKNOWN"),
        };
        tar.append_path_with_name(path, rel)?;
    }

    tar.finish()?;
    drop(tar);
    enc.finish()?;
    Ok(())
}

impl Cli {
    async fn handle_dump_and_fix(&self, cmd: &DumpAndFixCmd) -> Result<(), eyre::Error> {
        let output_dir = PathBuf::from("/sdcard/dump");

        let mut mem_dumper = MemDumper::new(&cmd.package, &output_dir);
        mem_dumper.prepare_dump()?;
        let (dumped_il2cpp_path, metadata_path) =
            mem_dumper.dump_memory(cmd.auto_launch, cmd.metadata_version)?;

        let save = cmd
            .save
            .clone()
            .unwrap_or(dumped_il2cpp_path.with_file_name("libil2cpp.fixed.so"));

        assert!(mem_dumper.original_il2cpp.exists());
        assert!(dumped_il2cpp_path.exists());

        let fixer = Il2CppSoFixer::new(&mem_dumper.original_il2cpp, &dumped_il2cpp_path, &save);
        fixer.fix_so()?;

        if cmd.check {
            let _binary = Il2CppBinary::load_from_file(&save, &metadata_path)?;
        }

        tracing::info!("Dumped and fixed libil2cpp.so successfully.");

        let original_il2cpp = mem_dumper.original_il2cpp.clone();
        let fixed_il2cpp = save.clone();
        let metadata = metadata_path.clone();

        tracing::info!("Original libil2cpp.so: {}", original_il2cpp.display());
        tracing::info!("Fixed libil2cpp.so: {}", fixed_il2cpp.display());
        tracing::info!("Dumped global-metadata.dat: {}", metadata.display());

        if cmd.compress {
            let tar_zst_path = match &cmd.compress_output_path {
                Some(path) => path.clone(),
                None => fixed_il2cpp
                    .with_file_name("pack")
                    .with_extension("tar.zst"),
            };

            pack_files_tar_zst(
                &tar_zst_path,
                &[&original_il2cpp, &fixed_il2cpp, &metadata],
                cmd.compress_level,
            )?;
            tracing::info!("Packed file: {}", tar_zst_path.display());

            let packed_size = std::fs::metadata(&tar_zst_path)?.len();
            let human_size = humansize::format_size(packed_size, humansize::DECIMAL);
            tracing::info!("Packed file size: {human_size}");

            if cmd.cos.enabled {
                tracing::info!("Uploading to qcos...");

                if cmd.cos.secret_id.is_empty()
                    || cmd.cos.secret_key.is_empty()
                    || cmd.cos.bucket.is_empty()
                {
                    eyre::bail!("qcos configuration is incomplete.");
                }

                let zst_file_name = tar_zst_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .ok_or_else(|| eyre::eyre!("invalid tar.zst file name"))?;

                let client = Client::new(
                    &cmd.cos.secret_id,
                    &cmd.cos.secret_key,
                    &cmd.cos.region,
                    &cmd.cos.bucket,
                );
                let res = client
                    .put_object(
                        &PathBuf::from(&tar_zst_path),
                        &format!("/{}", zst_file_name),
                        Some(mime::APPLICATION_OCTET_STREAM),
                        None,
                    )
                    .await;

                if res.error_no != ErrNo::SUCCESS {
                    tracing::error!("Failed to upload backup to COS: {:?}", res);
                } else {
                    tracing::info!("Uploaded backup to COS: {}", zst_file_name);
                }
            }
        }

        // cleanup dump directory
        // std::fs::remove_dir_all(&output_dir)?;

        Ok(())
    }

    pub async fn drive(self) -> Result<(), eyre::Error> {
        let args = Cli::parse();

        let log_level = if args.debug {
            tracing::Level::DEBUG
        } else {
            tracing::Level::INFO
        };

        tracing_subscriber::fmt().with_max_level(log_level).init();

        let version = render_testament!(TESTAMENT).leak();

        tracing::info!(version = version, "starting ark-elf cli application");

        match &args.command {
            Commands::DumpAndFix(cmd) => {
                if !cfg!(target_os = "android") {
                    eyre::bail!("This command can only run on Android");
                }
                self.handle_dump_and_fix(cmd).await?;
            }
            Commands::ACELikeSoFix(cmd) => {
                let fixer = Il2CppSoFixer::new(&cmd.original, &cmd.dumped, &cmd.output);
                fixer.fix_so()?;
                tracing::info!("Fixed libil2cpp.so successfully: {}", cmd.output.display());
            }
            Commands::MetadataFromGameAssembly(cmd) => {
                let dumper = GlobalMetadataDumper::new(&cmd.input, &cmd.output);
                dumper.dump_metadata()?;
                tracing::info!(
                    "Extracted global-metadata.dat successfully. Output: {}",
                    dumper.output.display()
                );
            }
            Commands::DecryptMetadataStrings(cmd) => {
                let decryptor = MetadataStringDecryptor::new(&cmd.input);
                decryptor.decrypt_strings(cmd.debug)?;
                tracing::info!("Decrypted global-metadata.dat strings successfully.");
            }
        }

        Ok(())
    }
}
