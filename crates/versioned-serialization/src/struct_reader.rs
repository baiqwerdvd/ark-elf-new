use std::io::{Cursor, Read};

use byteorder::{BigEndian, LittleEndian, ReadBytesExt};
use bytes::Bytes;
use get_size2::GetSize;

use crate::StructVersion;

#[derive(Debug, thiserror::Error)]
pub enum BinaryReaderError {
    #[error("Failed to read from binary stream")]
    Io(#[from] std::io::Error),
    //InvalidEnumDiscriminant
    #[error("Invalid enum discriminant for {enum_name}: {discriminant}")]
    InvalidEnumDiscriminant {
        enum_name: &'static str,
        discriminant: u32,
    },
    #[error("{0}")]
    Custom(String),
}

pub trait VersionedReadable {
    fn read(reader: &mut BinaryReader, version: &StructVersion) -> Result<Self, BinaryReaderError>
    where
        Self: Sized;
    fn size(version: &StructVersion, is32bit: bool) -> usize;
}

impl VersionedReadable for i8 {
    fn read(
        reader: &mut BinaryReader,
        _version: &StructVersion,
    ) -> Result<Self, BinaryReaderError> {
        reader.read_i8()
    }

    fn size(_version: &StructVersion, _is32bit: bool) -> usize {
        1
    }
}

impl VersionedReadable for i32 {
    fn read(
        reader: &mut BinaryReader,
        _version: &StructVersion,
    ) -> Result<Self, BinaryReaderError> {
        reader.read_i32()
    }

    fn size(_version: &StructVersion, _is32bit: bool) -> usize {
        4
    }
}

impl VersionedReadable for u32 {
    fn read(
        reader: &mut BinaryReader,
        _version: &StructVersion,
    ) -> Result<Self, BinaryReaderError> {
        reader.read_u32()
    }

    fn size(_version: &StructVersion, _is32bit: bool) -> usize {
        4
    }
}

impl VersionedReadable for u64 {
    fn read(
        reader: &mut BinaryReader,
        _version: &StructVersion,
    ) -> Result<Self, BinaryReaderError> {
        reader.read_u64()
    }

    fn size(_version: &StructVersion, _is32bit: bool) -> usize {
        8
    }
}

impl VersionedReadable for [u8; 8] {
    fn read(
        reader: &mut BinaryReader,
        _version: &StructVersion,
    ) -> Result<Self, BinaryReaderError> {
        let mut array = [0u8; 8];
        reader.cursor.read_exact(&mut array)?;
        Ok(array)
    }

    fn size(_version: &StructVersion, _is32bit: bool) -> usize {
        8
    }
}

#[derive(Debug, Clone, GetSize)]
pub struct BinaryReader {
    #[get_size(ignore)]
    pub cursor: Cursor<Bytes>,
    is_little_endian: bool,
    is_32bit: bool,
    metadata_version: StructVersion,
}

impl BinaryReader {
    pub fn new(bytes: Bytes, is_little_endian: bool, is_32bit: bool) -> Self {
        Self {
            cursor: Cursor::new(bytes),
            is_little_endian,
            is_32bit,
            metadata_version: StructVersion::default(),
        }
    }

    pub fn metadata_version(&self) -> &StructVersion {
        &self.metadata_version
    }

    pub fn set_position(&mut self, position: u64) {
        self.cursor.set_position(position);
    }

    pub fn position(&self) -> u64 {
        self.cursor.position()
    }

    pub fn set_metadata_version(&mut self, version: &StructVersion) {
        self.metadata_version = version.clone();
    }

    pub fn read_versioned_object<T: VersionedReadable>(
        &mut self,
        position: u64,
    ) -> Result<T, BinaryReaderError> {
        self.cursor.set_position(position);
        T::read(self, &self.metadata_version.clone())
    }

    pub fn read_versioned_object_without_pos<T: VersionedReadable>(
        &mut self,
    ) -> Result<T, BinaryReaderError> {
        T::read(self, &self.metadata_version.clone())
    }

    pub fn read_versioned_object_array<T: VersionedReadable>(
        &mut self,
        addr: i32,
        count: usize,
    ) -> Result<Vec<T>, BinaryReaderError> {
        self.cursor.set_position(addr as u64);
        let mut vec = Vec::new();
        for _ in 0..count {
            vec.push(self.read_versioned_object_without_pos()?);
        }
        Ok(vec)
    }

    pub fn read_nuint(&mut self) -> Result<u64, BinaryReaderError> {
        if self.is_32bit {
            Ok(self.read_u32()? as u64)
        } else {
            self.read_u64()
        }
    }

    pub fn read_primitive_array<T: VersionedReadable>(
        &mut self,
        addr: i32,
        count: i32,
    ) -> Result<Vec<T>, BinaryReaderError> {
        self.cursor.set_position(addr as u64);
        let mut vec = Vec::with_capacity(count as usize);
        for _ in 0..count {
            vec.push(T::read(self, &self.metadata_version.clone())?);
        }
        Ok(vec)
    }

    pub fn read_null_terminated_string(&mut self, addr: u32) -> String {
        self.cursor.set_position(addr as u64);
        let mut bytes = vec![];
        while let Ok(byte) = self.read_u8() {
            if byte == 0 {
                break;
            }
            bytes.push(byte);
        }
        String::from_utf8_lossy(&bytes).into_owned()
    }

    pub fn read_fixed_length_string(&mut self, addr: i32, length: i32) -> String {
        self.cursor.set_position(addr as u64);
        let mut bytes = vec![];
        for _ in 0..length {
            let byte = self.read_u8().unwrap_or(0);
            if byte == 0 {
                break;
            }
            bytes.push(byte);
        }
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

impl BinaryReader {
    pub fn read_i8(&mut self) -> Result<i8, BinaryReaderError> {
        Ok(self.cursor.read_i8()?)
    }

    pub fn read_u8(&mut self) -> Result<u8, BinaryReaderError> {
        Ok(self.cursor.read_u8()?)
    }

    pub fn read_i16(&mut self) -> Result<i16, BinaryReaderError> {
        if self.is_little_endian {
            Ok(self.cursor.read_i16::<LittleEndian>()?)
        } else {
            Ok(self.cursor.read_i16::<BigEndian>()?)
        }
    }

    pub fn read_u16(&mut self) -> Result<u16, BinaryReaderError> {
        if self.is_little_endian {
            Ok(self.cursor.read_u16::<LittleEndian>()?)
        } else {
            Ok(self.cursor.read_u16::<BigEndian>()?)
        }
    }

    pub fn read_i32(&mut self) -> Result<i32, BinaryReaderError> {
        if self.is_little_endian {
            Ok(self.cursor.read_i32::<LittleEndian>()?)
        } else {
            Ok(self.cursor.read_i32::<BigEndian>()?)
        }
    }

    pub fn read_u32(&mut self) -> Result<u32, BinaryReaderError> {
        if self.is_little_endian {
            Ok(self.cursor.read_u32::<LittleEndian>()?)
        } else {
            Ok(self.cursor.read_u32::<BigEndian>()?)
        }
    }

    pub fn read_i64(&mut self) -> Result<i64, BinaryReaderError> {
        if self.is_little_endian {
            Ok(self.cursor.read_i64::<LittleEndian>()?)
        } else {
            Ok(self.cursor.read_i64::<BigEndian>()?)
        }
    }

    pub fn read_u64(&mut self) -> Result<u64, BinaryReaderError> {
        if self.is_little_endian {
            Ok(self.cursor.read_u64::<LittleEndian>()?)
        } else {
            Ok(self.cursor.read_u64::<BigEndian>()?)
        }
    }

    pub fn read_bool(&mut self) -> Result<bool, BinaryReaderError> {
        Ok(self.cursor.read_u8()? != 0)
    }
}
