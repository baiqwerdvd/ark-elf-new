use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

use crate::{MethodIndex, PropertyAttributes, StringIndex};

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppPropertyDefinition {
    pub name_index: StringIndex,
    pub get: MethodIndex,
    pub set: MethodIndex,
    pub attrs: PropertyAttributes,
    #[version_condition(less_than = "24.0")]
    pub custom_attribute_index: i32,
    #[version_condition(greater_than = "19.0")]
    pub token: u32,
}
