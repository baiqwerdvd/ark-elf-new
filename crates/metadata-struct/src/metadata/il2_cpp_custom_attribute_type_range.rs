use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppCustomAttributeTypeRange {
    #[version_condition(greater_than = "24.1")]
    pub token: u32,
    pub start: i32,
    pub count: i32,
}
