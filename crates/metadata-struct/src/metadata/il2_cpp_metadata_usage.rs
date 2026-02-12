use std::fmt;

use get_size2::GetSize;
use num_traits::FromPrimitive;
use versioned_serialization::VersionedStruct;

use crate::Il2CppMetadataUsageType;

type EncodedMethodIndex = u32;

const TYPE_MASK: u32 = 0b111u32 << 29;
const INFLATED_MASK: u32 = 0b1;
const INDEX_MASK: u32 = !(TYPE_MASK | INFLATED_MASK);

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppMetadataUsage {
    encoded_value: EncodedMethodIndex,
}

impl Il2CppMetadataUsage {
    pub fn r#type(&self) -> Il2CppMetadataUsageType {
        Il2CppMetadataUsageType::from_u32((self.encoded_value & TYPE_MASK) >> 29)
            .unwrap_or_default()
    }

    pub fn index(&self) -> u32 {
        (self.encoded_value & INDEX_MASK) >> 1
    }

    pub fn inflated(&self) -> bool {
        (self.encoded_value & INFLATED_MASK) == 1
    }
}

impl fmt::Display for Il2CppMetadataUsage {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} @ 0x{:X}", self.r#type(), self.index())
    }
}
