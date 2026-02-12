use std::{
    fmt,
    hash::{Hash, Hasher},
    marker::PhantomData,
};

use get_size2::GetSize;

use crate::{BinaryReader, BinaryReaderError, StructVersion, VersionedReadable};

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize, GetSize)]
pub struct Pointer<T> {
    value: u64,
    _marker: PhantomData<T>,
}

impl<T> Pointer<T> {
    pub fn new(value: u64) -> Self {
        Self {
            value,
            _marker: PhantomData,
        }
    }

    pub fn pointer_value(&self) -> u64 {
        self.value
    }

    pub fn is_null(&self) -> bool {
        self.value == 0
    }
}

impl<T> VersionedReadable for Pointer<T> {
    fn read(
        reader: &mut BinaryReader,
        _version: &StructVersion,
    ) -> Result<Self, BinaryReaderError> {
        let value = reader.read_nuint()?;
        Ok(Self::new(value))
    }

    fn size(_version: &StructVersion, is32bit: bool) -> usize {
        if is32bit { 4 } else { 8 }
    }
}

impl<T> fmt::Debug for Pointer<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Pointer(0x{:X})", self.value)
    }
}

impl<T> PartialEq for Pointer<T> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}
impl<T> Eq for Pointer<T> {}

impl<T> From<u64> for Pointer<T> {
    fn from(value: u64) -> Self {
        Self::new(value)
    }
}

impl<T> Hash for Pointer<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}
