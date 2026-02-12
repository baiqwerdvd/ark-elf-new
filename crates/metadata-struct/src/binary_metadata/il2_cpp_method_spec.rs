use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

use crate::MethodIndex;

type GenericInstIndex = i32;

#[derive(
    Debug,
    Default,
    Clone,
    VersionedStruct,
    serde::Serialize,
    serde::Deserialize,
    Eq,
    PartialEq,
    Hash,
    GetSize,
)]
#[repr(C)]
pub struct Il2CppMethodSpec {
    pub method_definition_index: MethodIndex,
    pub class_index_index: GenericInstIndex,
    pub method_index_index: GenericInstIndex,
}
