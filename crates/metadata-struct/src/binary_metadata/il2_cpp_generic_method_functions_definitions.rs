use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

use crate::Il2CppGenericMethodIndices;

type GenericMethodIndex = i32;

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppGenericMethodFunctionsDefinitions {
    pub generic_method_index: GenericMethodIndex,
    pub indices: Il2CppGenericMethodIndices,
}
