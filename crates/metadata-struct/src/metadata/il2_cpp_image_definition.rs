use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

use crate::{AssemblyIndex, CustomAttributeIndex, MethodIndex, StringIndex, TypeDefinitionIndex};

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppImageDefinition {
    pub name_index: StringIndex,
    pub assembly_index: AssemblyIndex,
    pub type_start: TypeDefinitionIndex,
    pub type_count: u32,
    #[version_condition(greater_than = "24.0")]
    pub exported_type_start: TypeDefinitionIndex,
    #[version_condition(greater_than = "24.0")]
    pub exported_type_count: u32,
    pub entry_point_index: MethodIndex,
    #[version_condition(greater_than = "19.0")]
    pub token: u32,
    #[version_condition(greater_than = "24.1")]
    pub custom_attribute_start: CustomAttributeIndex,
    #[version_condition(greater_than = "24.1")]
    pub custom_attribute_count: u32,
}

impl Il2CppImageDefinition {
    pub fn is_valid(&self) -> bool {
        self.name_index.0 != 0
    }
}
