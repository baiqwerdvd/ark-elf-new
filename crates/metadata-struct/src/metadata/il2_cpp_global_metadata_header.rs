use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

use crate::Il2CppSectionMetadata;

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppGlobalMetadataHeader {
    pub sanity: i32,
    pub version: i32,
    #[version_condition(less_than = "35.0")]
    pub string_literal_offset: i32,
    #[version_condition(less_than = "35.0")]
    pub string_literal_size: i32,
    #[version_condition(less_than = "35.0")]
    pub string_literal_data_offset: i32,
    #[version_condition(less_than = "35.0")]
    pub string_literal_data_size: i32,
    #[version_condition(less_than = "35.0")]
    pub string_offset: i32,
    #[version_condition(less_than = "35.0")]
    pub string_size: i32,
    #[version_condition(less_than = "35.0")]
    pub events_offset: i32,
    #[version_condition(less_than = "35.0")]
    pub events_size: i32,
    #[version_condition(less_than = "35.0")]
    pub properties_offset: i32,
    #[version_condition(less_than = "35.0")]
    pub properties_size: i32,
    #[version_condition(less_than = "35.0")]
    pub methods_offset: i32,
    #[version_condition(less_than = "35.0")]
    pub methods_size: i32,
    #[version_condition(greater_than = "16.0")]
    #[version_condition(equal_to = "16.0")]
    pub parameter_default_values_offset: i32,
    #[version_condition(greater_than = "16.0", less_than = "35.0")]
    #[version_condition(equal_to = "16.0")]
    pub parameter_default_values_size: i32,
    #[version_condition(less_than = "35.0")]
    pub field_default_values_offset: i32,
    #[version_condition(less_than = "35.0")]
    pub field_default_values_size: i32,
    #[version_condition(less_than = "35.0")]
    pub field_and_parameter_default_value_data_offset: i32,
    #[version_condition(less_than = "35.0")]
    pub field_and_parameter_default_value_data_size: i32,
    #[version_condition(greater_than = "16.0", less_than = "35.0")]
    pub field_marshaled_sizes_offset: i32,
    #[version_condition(greater_than = "16.0", less_than = "35.0")]
    pub field_marshaled_sizes_size: i32,
    #[version_condition(less_than = "35.0")]
    pub parameters_offset: i32,
    #[version_condition(less_than = "35.0")]
    pub parameters_size: i32,
    #[version_condition(less_than = "35.0")]
    pub fields_offset: i32,
    #[version_condition(less_than = "35.0")]
    pub fields_size: i32,
    #[version_condition(less_than = "35.0")]
    pub generic_parameters_offset: i32,
    #[version_condition(less_than = "35.0")]
    pub generic_parameters_size: i32,
    #[version_condition(less_than = "35.0")]
    pub generic_parameter_constraints_offset: i32,
    #[version_condition(less_than = "35.0")]
    pub generic_parameter_constraints_size: i32,
    #[version_condition(less_than = "35.0")]
    pub generic_containers_offset: i32,
    #[version_condition(less_than = "35.0")]
    pub generic_containers_size: i32,
    #[version_condition(less_than = "35.0")]
    pub nested_types_offset: i32,
    #[version_condition(less_than = "35.0")]
    pub nested_types_size: i32,
    #[version_condition(less_than = "35.0")]
    pub interfaces_offset: i32,
    #[version_condition(less_than = "35.0")]
    pub interfaces_size: i32,
    #[version_condition(less_than = "35.0")]
    pub vtable_methods_offset: i32,
    #[version_condition(less_than = "35.0")]
    pub vtable_methods_size: i32,
    #[version_condition(less_than = "35.0")]
    pub interface_offsets_offset: i32,
    #[version_condition(less_than = "35.0")]
    pub interface_offsets_size: i32,
    #[version_condition(less_than = "35.0")]
    pub type_definitions_offset: i32,
    #[version_condition(less_than = "35.0")]
    pub type_definitions_size: i32,
    #[version_condition(less_than = "24.1")]
    pub rgctx_entries_offset: i32,
    #[version_condition(less_than = "24.1")]
    pub rgctx_entries_count: i32,
    #[version_condition(greater_than = "16.0", less_than = "35.0")]
    pub images_offset: i32,
    #[version_condition(greater_than = "16.0", less_than = "35.0")]
    pub images_size: i32,
    #[version_condition(greater_than = "16.0", less_than = "35.0")]
    pub assemblies_offset: i32,
    #[version_condition(greater_than = "16.0", less_than = "35.0")]
    pub assemblies_size: i32,
    #[version_condition(greater_than = "19.0", less_than = "24.5")]
    pub metadata_usage_lists_offset: i32,
    #[version_condition(greater_than = "19.0", less_than = "24.5")]
    pub metadata_usage_lists_count: i32,
    #[version_condition(greater_than = "19.0", less_than = "24.5")]
    pub metadata_usage_pairs_offset: i32,
    #[version_condition(greater_than = "19.0", less_than = "24.5")]
    pub metadata_usage_pairs_count: i32,
    #[version_condition(greater_than = "19.0", less_than = "35.0")]
    pub field_refs_offset: i32,
    #[version_condition(greater_than = "19.0", less_than = "35.0")]
    pub field_refs_size: i32,
    #[version_condition(greater_than = "20.0", less_than = "35.0")]
    pub referenced_assemblies_offset: i32,
    #[version_condition(greater_than = "20.0", less_than = "35.0")]
    pub referenced_assemblies_size: i32,
    #[version_condition(greater_than = "21.0", less_than = "27.2")]
    pub attributes_info_offset: i32,
    #[version_condition(greater_than = "21.0", less_than = "27.2")]
    pub attributes_info_count: i32,
    #[version_condition(greater_than = "21.0", less_than = "27.2")]
    pub attributes_types_offset: i32,
    #[version_condition(greater_than = "21.0", less_than = "27.2")]
    pub attributes_types_count: i32,
    #[version_condition(greater_than = "29.0", less_than = "35.0")]
    pub attribute_data_offset: i32,
    #[version_condition(greater_than = "29.0", less_than = "35.0")]
    pub attribute_data_size: i32,
    #[version_condition(greater_than = "29.0", less_than = "35.0")]
    pub attribute_data_range_offset: i32,
    #[version_condition(greater_than = "29.0", less_than = "35.0")]
    pub attribute_data_range_size: i32,
    #[version_condition(greater_than = "22.0", less_than = "35.0")]
    pub unresolved_indirect_call_parameter_types_offset: i32,
    #[version_condition(greater_than = "22.0", less_than = "35.0")]
    pub unresolved_indirect_call_parameter_types_size: i32,
    #[version_condition(greater_than = "22.0", less_than = "35.0")]
    pub unresolved_indirect_call_parameter_ranges_offset: i32,
    #[version_condition(greater_than = "22.0", less_than = "35.0")]
    pub unresolved_indirect_call_parameter_ranges_size: i32,
    #[version_condition(greater_than = "23.0", less_than = "35.0")]
    pub windows_runtime_type_names_offset: i32,
    #[version_condition(greater_than = "23.0", less_than = "35.0")]
    pub windows_runtime_type_names_size: i32,
    #[version_condition(greater_than = "27.0", less_than = "35.0")]
    pub windows_runtime_strings_offset: i32,
    #[version_condition(greater_than = "27.0", less_than = "35.0")]
    pub windows_runtime_strings_size: i32,
    #[version_condition(greater_than = "24.0", less_than = "35.0")]
    pub exported_type_definitions_offset: i32,
    #[version_condition(greater_than = "24.0", less_than = "35.0")]
    pub exported_type_definitions_size: i32,
    #[version_condition(greater_than = "38.0")]
    pub string_literals: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub string_literal_data: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub strings: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub events: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub properties: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub methods: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub parameter_default_values: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub field_default_values: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub field_and_parameter_default_value_data: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub field_marshaled_sizes: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub parameters: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub fields: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub generic_parameters: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub generic_parameter_constraints: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub generic_containers: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub nested_types: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub interfaces: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub vtable_methods: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub interface_offsets: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub type_definitions: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub images: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub assemblies: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub field_refs: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub referenced_assemblies: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub attribute_data: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub attribute_data_ranges: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub unresolved_indirect_call_parameter_types: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub unresolved_indirect_call_parameter_ranges: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub windows_runtime_type_names: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub windows_runtime_strings: Il2CppSectionMetadata,
    #[version_condition(greater_than = "38.0")]
    pub exported_type_definitions: Il2CppSectionMetadata,
}

impl Il2CppGlobalMetadataHeader {
    const VALID_SANITY: i32 = 0xFAB11BAFu32 as i32;

    pub fn is_valid(&self) -> bool {
        self.sanity == Self::VALID_SANITY
    }
}
