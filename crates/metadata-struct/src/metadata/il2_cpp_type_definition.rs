use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

use crate::{
    EventIndex, FieldIndex, GenericContainerIndex, Il2CppTypeDefinitionBitfield, InterfacesIndex,
    MethodIndex, NestedTypeIndex, PropertyIndex, StringIndex, TypeAttributes, TypeIndex,
    VTableIndex,
};

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppTypeDefinition {
    pub name_index: StringIndex,
    pub namespace_index: StringIndex,
    #[version_condition(less_than = "24.0")]
    pub custom_attribute_index: i32,
    pub by_val_type_index: TypeIndex,
    #[version_condition(less_than = "24.5")]
    pub by_ref_type_index: TypeIndex,
    pub declaring_type_index: TypeIndex,
    pub parent_index: TypeIndex,
    #[version_condition(less_than = "31.0")]
    pub element_type_index: TypeIndex,
    #[version_condition(less_than = "24.1")]
    pub rgctx_start_index: i32,
    #[version_condition(less_than = "24.1")]
    pub rgctx_count: i32,
    pub generic_container_index: GenericContainerIndex,
    #[version_condition(less_than = "22.0")]
    pub reverse_p_invoke_wrapper_index: i32,
    #[version_condition(less_than = "22.0")]
    pub marshaling_functions_index: i32,
    #[version_condition(greater_than = "21.0", less_than = "22.0")]
    pub ccw_function_index: i32,
    #[version_condition(greater_than = "21.0", less_than = "22.0")]
    pub guid_index: i32,
    pub flags: TypeAttributes,
    pub field_index: FieldIndex,
    pub method_index: MethodIndex,
    pub event_index: EventIndex,
    pub property_index: PropertyIndex,
    pub nested_type_index: NestedTypeIndex,
    pub interfaces_index: InterfacesIndex,
    pub vtable_index: VTableIndex,
    pub interface_offsets_start: InterfacesIndex,
    pub method_count: u16,
    pub property_count: u16,
    pub field_count: u16,
    pub event_count: u16,
    pub nested_type_count: u16,
    pub v_table_count: u16,
    pub interfaces_count: u16,
    pub interface_offsets_count: u16,
    pub bitfield: Il2CppTypeDefinitionBitfield,
    #[version_condition(greater_than = "19.0")]
    pub token: u32,
}
