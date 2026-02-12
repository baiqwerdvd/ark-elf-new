use std::path::{Path, PathBuf};

use crate::{error::ArkElfError, xxtea};

const METADATA_MAGIC: &[u8] = &[0xAF, 0x1B, 0xB1, 0xFA];

fn generate_key_u128() -> u128 {
    let a: u128 = 0x20u128 + 0x25;
    let b: u128 = (0x30u128 + 0x08) << 8;
    let c: u128 = (0x40u128 + 0x06) << 16;
    let d: u128 = (0x23u128 << 1) << 24;

    let z: u128 = {
        let x = (a ^ a) + (b & !b);
        x
    };

    a | b | c | d | z
}

struct Utf16Str {
    inner: Vec<u16>,
}

impl Utf16Str {
    fn from_bytes_le(bytes: &[u8]) -> Self {
        let inner = bytes
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .take_while(|&v| v != 0)
            .collect();

        Self { inner }
    }
}

impl std::fmt::Display for Utf16Str {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let string = String::from_utf16(&self.inner).map_err(|_| std::fmt::Error)?;
        write!(f, "{}", string)
    }
}

pub struct GlobalMetadataDumper {
    game_assembly: PathBuf,
    pub output: PathBuf,
}

impl GlobalMetadataDumper {
    pub fn new(game_assembly: &Path, output: &Path) -> Self {
        let output = if output.is_dir() {
            tracing::warn!(
                "Output path is a directory, using default file name 'global-metadata.dat'"
            );
            output.join("global-metadata.dat")
        } else {
            output.to_path_buf()
        };

        if let Some(parent) = output.parent() {
            tracing::debug!(
                "Creating output directory if not exists: {}",
                parent.display()
            );
            std::fs::create_dir_all(parent).expect("Failed to create output directory");
        }

        Self {
            game_assembly: game_assembly.to_path_buf(),
            output,
        }
    }

    pub fn dump_metadata(&self) -> Result<(), ArkElfError> {
        let data = std::fs::read(&self.game_assembly)?;
        let pe = goblin::pe::PE::parse(&data)?;

        let rsrc_sections: Vec<_> = pe
            .sections
            .iter()
            .filter(|s| s.name().is_ok_and(|name| name.starts_with(".rsrc")))
            .collect();

        let resources = pe
            .resource_data
            .as_ref()
            .ok_or(ArkElfError::NoWantedSectionFound)?;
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
        debug_assert!(target_section.is_some(), "CFG resource not found");

        let (rsrc, data_off) = target_section.unwrap();
        let start = rsrc.pointer_to_raw_data as usize + data_off;
        let end = rsrc.pointer_to_raw_data as usize + rsrc.size_of_raw_data as usize;

        let slice = &data[start..end];

        let trimmed_len = slice
            .iter()
            .rposition(|&b| b != 0)
            .map(|i| i + 1)
            .unwrap_or(0);

        debug_assert!(trimmed_len > 0, "Trimmed length should be greater than 0");

        let key = generate_key_u128();
        let decrypted = xxtea::decrypt_u128_key(&slice[..trimmed_len], key);

        // check magic bytes
        if &decrypted[..4] != METADATA_MAGIC {
            return Err(ArkElfError::MetadataMagicNotFound);
        }

        std::fs::write(&self.output, &decrypted)?;

        Ok(())
    }
}
