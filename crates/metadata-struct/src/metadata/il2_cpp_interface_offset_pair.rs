use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

use crate::TypeIndex;

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppInterfaceOffsetPair {
    pub interface_type_index: TypeIndex,
    pub offset: i32,
}
