use std::io::Read;

use get_size2::GetSize;
use versioned_serialization::{BinaryReader, BinaryReaderError, StructVersion, VersionedReadable};

#[derive(Clone, Default, GetSize)]
pub struct Il2CppGuid {
    pub data: [u8; 16],
}

impl VersionedReadable for Il2CppGuid {
    fn read(
        reader: &mut BinaryReader,
        _version: &StructVersion,
    ) -> Result<Self, BinaryReaderError> {
        let mut data = [0u8; 16];
        reader.cursor.read_exact(&mut data)?;
        Ok(Il2CppGuid { data })
    }

    fn size(_version: &StructVersion, _is32bit: bool) -> usize {
        16
    }
}
