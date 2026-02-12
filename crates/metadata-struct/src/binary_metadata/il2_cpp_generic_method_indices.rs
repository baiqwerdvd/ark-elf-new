use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

use crate::MethodIndex;

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppGenericMethodIndices {
    pub method_index: MethodIndex,
    pub invoker_index: MethodIndex,
    #[version_condition(equal_to = "24.5")]
    #[version_condition(greater_than = "27.1")]
    pub adjustor_thunk_index: MethodIndex,
}
