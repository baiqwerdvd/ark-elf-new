use get_size2::GetSize;
use versioned_serialization::{Pointer, VersionedStruct};

use crate::{Il2CppGuid, Il2CppMethodPointer, Il2CppType};

type PInvokeMarshalToNativeFunc = Il2CppMethodPointer;
type PInvokeMarshalFromNativeFunc = Il2CppMethodPointer;
type PInvokeMarshalCleanupFunc = Il2CppMethodPointer;
type CreateCCWFunc = Il2CppMethodPointer;

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppInteropData {
    pub delegate_p_invoke_wrapper_function: Il2CppMethodPointer,
    pub p_invoke_marshal_to_native_function: PInvokeMarshalToNativeFunc,
    pub p_invoke_marshal_from_native_function: PInvokeMarshalFromNativeFunc,
    pub p_invoke_marshal_cleanup_function: PInvokeMarshalCleanupFunc,
    pub create_ccw_function: CreateCCWFunc,
    pub guid: Pointer<Il2CppGuid>,
    pub r#type: Pointer<Il2CppType>,
}
