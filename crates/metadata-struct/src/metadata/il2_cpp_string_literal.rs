use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

use crate::StringLiteralIndex;

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppStringLiteral {
    #[version_condition(less_than = "31.0")]
    pub length: u32,
    pub data_index: StringLiteralIndex,
}
