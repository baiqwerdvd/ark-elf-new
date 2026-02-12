use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

use crate::{FieldIndex, TypeIndex};

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppFieldRef {
    pub type_index: TypeIndex,
    pub field_index: FieldIndex,
}
