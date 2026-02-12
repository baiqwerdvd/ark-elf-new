use thiserror::Error;

#[derive(Error, Debug)]
pub enum ArkElfError {
    #[error("Failed to parse Elf header with error {0}")]
    ParseElfHeader(#[from] goblin::error::Error),

    #[error("Failed to convert bytes to UTF-8 string: {0}")]
    Utf8Error(#[from] std::string::FromUtf8Error),

    #[error("Int parse error: {0}")]
    IntParseError(#[from] std::num::ParseIntError),

    #[error("Failed to get target pid")]
    GetPidError,

    #[error("Load Il2Cpp file error: {0}")]
    LoadIl2CppError(String),

    #[error("Failed to prase Il2CppTypeEnum: {0}")]
    ParseIl2CppTypeEnumError(u32),

    #[error("Failed to parse Il2CppMetadataUsage: {0}")]
    ParseIl2CppMetadataUsageError(u32),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Process not found: {0}")]
    ProcessNotFound(String),

    #[error("Invalid memory range format")]
    InvalidMemoryRange,

    #[error("Invalid memory map format")]
    InvalidMemoryMapFormat,

    #[error("Failed to execute pm command: {0}")]
    PmCommandError(String),

    #[error("No wanted section found in the ELF file")]
    NoWantedSectionFound,

    #[error("Metadata magic not found")]
    MetadataMagicNotFound,
}
