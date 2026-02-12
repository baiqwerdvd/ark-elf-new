use get_size2::GetSize;
use num_traits::FromPrimitive;
use versioned_serialization::VersionedStruct;

use crate::PackingSize;

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppTypeDefinitionBitfield {
    pub value: u32,
}

impl Il2CppTypeDefinitionBitfield {
    pub fn value_type(&self) -> bool {
        (self.value & 1) == 1
    }

    pub fn enum_type(&self) -> bool {
        ((self.value >> 1) & 1) == 1
    }

    pub fn has_finalize(&self) -> bool {
        ((self.value >> 2) & 1) == 1
    }

    pub fn has_cctor(&self) -> bool {
        ((self.value >> 3) & 1) == 1
    }

    pub fn is_blittable(&self) -> bool {
        ((self.value >> 4) & 1) == 1
    }

    pub fn is_import_or_windows_runtime(&self) -> bool {
        ((self.value >> 5) & 1) == 1
    }

    pub fn packing_size(&self) -> PackingSize {
        PackingSize::from_u8(((self.value >> 6) & 0b1111) as u8).unwrap()
    }

    pub fn default_packing_size(&self) -> bool {
        ((self.value >> 10) & 1) == 1
    }

    pub fn default_class_size(&self) -> bool {
        ((self.value >> 11) & 1) == 1
    }

    pub fn class_size(&self) -> PackingSize {
        PackingSize::from_u8(((self.value >> 12) & 0b1111) as u8).unwrap()
    }

    pub fn is_by_ref_like(&self) -> bool {
        ((self.value >> 13) & 1) == 1
    }
}
