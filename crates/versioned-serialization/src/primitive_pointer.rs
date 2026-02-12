use std::{
    fmt,
    hash::{Hash, Hasher},
    marker::PhantomData,
};

use get_size2::GetSize;

use crate::{BinaryReader, BinaryReaderError, StructVersion, VersionedReadable};

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize, GetSize)]
pub struct PrimitivePointer<T> {
    value: u64,
    _marker: PhantomData<T>,
}

impl<T> PrimitivePointer<T> {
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

impl<T> VersionedReadable for PrimitivePointer<T> {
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

impl<T> fmt::Debug for PrimitivePointer<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PrimitivePointer(0x{:X})", self.value)
    }
}

impl<T> PartialEq for PrimitivePointer<T> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl<T> Eq for PrimitivePointer<T> {}

impl<T> Hash for PrimitivePointer<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}
