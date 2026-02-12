use std::path::{Path, PathBuf};

use crate::error::ArkElfError;

pub struct MetadataStringDecryptor {
    input: PathBuf,
    output: PathBuf,
}

impl MetadataStringDecryptor {
    pub fn new(input: &Path) -> Self {
        let output = input.with_file_name("global-metadata-decrypted.dat");
        Self {
            input: input.to_path_buf(),
            output,
        }
    }

    pub fn decrypt_strings(&self, debug: bool) -> Result<(), ArkElfError> {
        let mut data = std::fs::read(&self.input)?;
        let literal_count = u32::from_le_bytes([data[12], data[13], data[14], data[15]]);
        let info_offset = u32::from_le_bytes([data[8], data[9], data[10], data[11]]);
        let data_offset = u32::from_le_bytes([data[16], data[17], data[18], data[19]]);
        let entry_count = literal_count / 8;

        let need_print_count = 100;
        tracing::info!("literal_count = {}", literal_count);

        for i in 0..entry_count {
            let entry_offset = info_offset + i * 8;
            let length = u32::from_le_bytes([
                data[entry_offset as usize],
                data[entry_offset as usize + 1],
                data[entry_offset as usize + 2],
                data[entry_offset as usize + 3],
            ]);
            let offset = u32::from_le_bytes([
                data[entry_offset as usize + 4],
                data[entry_offset as usize + 5],
                data[entry_offset as usize + 6],
                data[entry_offset as usize + 7],
            ]);
            let data_pos = data_offset + offset;
            if (data_pos + length) as usize > data.len() {
                tracing::warn!("Skip invalid offset={} length={}", offset, length);
                continue;
            }

            if debug {
                let cur_string = &data[data_pos as usize..(data_pos + length) as usize];

                if i < need_print_count {
                    if let Ok(s) = String::from_utf8(cur_string.to_vec()) {
                        tracing::info!("String[{}]: {}", i, s);
                    }
                } else if i == need_print_count {
                    tracing::info!("... (more strings not shown) ...");
                }
            }

            let xor_key = (length ^ 0x2E) & 0xFF;
            for j in 0..length {
                let pos = (data_pos + j) as usize;
                data[pos] ^= xor_key as u8;
            }
            let decrypted_string = &data[data_pos as usize..(data_pos + length) as usize];

            if debug {
                if i < need_print_count
                    && let Ok(s) = String::from_utf8(decrypted_string.to_vec())
                {
                    tracing::info!("Decrypted String[{}]: {}", i, s);
                }
                if i == need_print_count {
                    tracing::info!("... (more decrypted strings not shown) ...");
                }
            }
        }

        std::fs::write(&self.output, &data)?;

        Ok(())
    }
}
