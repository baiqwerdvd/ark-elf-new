use get_size2::GetSize;
use versioned_serialization::{PrimitivePointer, VersionedStruct};

use crate::Il2CppMethodPointer;

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppTokenIndexMethodTuple {
    pub token: u32,
    pub index: i32,
    pub method: PrimitivePointer<Il2CppMethodPointer>,
    pub generic_method_index: u32,
}
