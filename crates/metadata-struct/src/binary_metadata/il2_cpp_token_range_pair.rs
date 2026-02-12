use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

use crate::Il2CppRange;

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppTokenRangePair {
    pub token: u32,
    pub range: Il2CppRange,
}
