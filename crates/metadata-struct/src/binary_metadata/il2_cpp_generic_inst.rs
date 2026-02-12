use get_size2::GetSize;
use versioned_serialization::{Pointer, VersionedStruct};

use crate::Il2CppType;

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppGenericInst {
    #[versioned_struct(native_integer)]
    pub type_argc: u32,
    pub type_argv: Pointer<Pointer<Il2CppType>>,
}
