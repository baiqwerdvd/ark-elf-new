use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

use crate::Il2CppMethodPointer;

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppTokenAdjustorThunkPair {
    #[versioned_struct(native_integer)]
    pub token: u32,
    pub adjustor_thunk: Il2CppMethodPointer,
}
