use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

use crate::{GenericContainerIndex, ParameterIndex, StringIndex, TypeDefinitionIndex, TypeIndex};

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppMethodDefinition {
    pub name_index: StringIndex,
    #[version_condition(greater_than = "16.0")]
    pub declaring_type: TypeDefinitionIndex,
    pub return_type: TypeIndex,
    #[version_condition(greater_than = "31.0")]
    pub return_parameter_token: u32,
    pub parameter_start: ParameterIndex,
    #[version_condition(less_than = "24.0")]
    pub custom_attribute_index: i32,
    pub generic_container_index: GenericContainerIndex,
    #[version_condition(less_than = "24.1")]
    pub method_index: i32,
    #[version_condition(less_than = "24.1")]
    pub invoker_index: i32,
    #[version_condition(less_than = "24.1")]
    pub reverse_p_invoke_wrapper_index: i32,
    #[version_condition(less_than = "24.1")]
    pub rgctx_start_index: i32,
    #[version_condition(less_than = "24.1")]
    pub rgctx_count: i32,
    pub token: u32,
    pub flags: u16,
    pub impl_flags: u16,
    pub slot: u16,
    pub parameter_count: u16,
}
