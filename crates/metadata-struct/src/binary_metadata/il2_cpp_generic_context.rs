use get_size2::GetSize;
use versioned_serialization::{Pointer, VersionedStruct};

use crate::Il2CppGenericInst;

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppGenericContext {
    pub class_inst: Pointer<Il2CppGenericInst>,
    pub method_inst: Pointer<Il2CppGenericInst>,
}
