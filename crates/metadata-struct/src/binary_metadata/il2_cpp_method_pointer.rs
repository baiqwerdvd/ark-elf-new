use std::{
    fmt,
    hash::{Hash, Hasher},
};

use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

#[derive(Clone, Copy, Default, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
pub struct Il2CppMethodPointer {
    pub addr: u64,
    #[versioned_struct(native_integer)]
    pub value: u64,
}

impl Il2CppMethodPointer {
    pub const NULL: Self = Self { addr: 0, value: 0 };

    pub fn new(addr: u64) -> Self {
        Self { addr, value: addr }
    }

    pub fn is_null(&self) -> bool {
        self.value == 0
    }
}

impl fmt::Debug for Il2CppMethodPointer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "0x{:X}", self.value)
    }
}

impl PartialEq for Il2CppMethodPointer {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for Il2CppMethodPointer {}

impl Hash for Il2CppMethodPointer {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}
