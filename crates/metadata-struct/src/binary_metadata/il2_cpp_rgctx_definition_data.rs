use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

use crate::{MethodIndex, TypeIndex};

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppRgctxDefinitionData {
    value: i32,
}

impl Il2CppRgctxDefinitionData {
    pub fn method_index(&self) -> MethodIndex {
        self.value.into()
    }

    pub fn type_index(&self) -> TypeIndex {
        self.value.into()
    }
}
