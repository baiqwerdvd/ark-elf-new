use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

use crate::GenericParameterIndex;

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppGenericContainer {
    pub owner_index: i32,
    pub type_argc: i32,
    pub is_method: i32,
    pub generic_parameter_start: GenericParameterIndex,
}
