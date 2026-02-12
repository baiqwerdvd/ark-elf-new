use get_size2::GetSize;
use versioned_serialization::{Pointer, VersionedStruct};

use crate::{Il2CppMethodPointer, Il2CppType};

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppWindowsRuntimeFactoryTableEntry {
    pub r#type: Pointer<Il2CppType>,
    pub create_factory_function: Il2CppMethodPointer,
}
