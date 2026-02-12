use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

use crate::{DefaultValueDataIndex, ParameterIndex, TypeIndex};

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppParameterDefaultValue {
    pub parameter_index: ParameterIndex,
    pub type_index: TypeIndex,
    pub data_index: DefaultValueDataIndex,
}
