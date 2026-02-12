use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

use crate::{DefaultValueDataIndex, FieldIndex, TypeIndex};

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppFieldDefaultValue {
    pub field_index: FieldIndex,
    pub type_index: TypeIndex,
    pub data_index: DefaultValueDataIndex,
}
