use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

use crate::{GenericContainerIndex, GenericParameterConstraintIndex, StringIndex};

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppGenericParameter {
    pub owner_index: GenericContainerIndex,
    pub name_index: StringIndex,
    pub constraints_start: GenericParameterConstraintIndex,
    pub constraints_count: i16,
    pub num: u16,
    pub flags: u16,
}
