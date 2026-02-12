use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

use crate::{CustomAttributeIndex, Il2CppAssemblyNameDefinition, ImageIndex};

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppAssemblyDefinition {
    pub image_index: ImageIndex,
    pub token: u32,
    pub custom_attribute_index: CustomAttributeIndex,
    pub referenced_assembly_start: i32,
    pub referenced_assembly_count: i32,
    pub aname: Il2CppAssemblyNameDefinition,
    // [FieldOffset(20 + 52)]
    // [VersionCondition(GreaterThan = "38.0")]
    // public uint ModuleToken;
}
