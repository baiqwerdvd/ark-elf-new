use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

use crate::{Il2CppMetadataUsage, TypeIndex};

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppRgctxConstrainedData {
    pub type_index: TypeIndex,
    pub encoded_method_index: Il2CppMetadataUsage,
}
