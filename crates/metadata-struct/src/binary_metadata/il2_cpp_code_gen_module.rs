use get_size2::GetSize;
use versioned_serialization::{Pointer, PrimitivePointer, VersionedStruct};

use crate::{
    Il2CppMethodPointer, Il2CppRgctxDefinition, Il2CppTokenAdjustorThunkPair,
    Il2CppTokenIndexMethodTuple, Il2CppTokenRangePair,
};

#[derive(
    Debug,
    Default,
    Clone,
    VersionedStruct,
    serde::Serialize,
    serde::Deserialize,
    Hash,
    Eq,
    PartialEq,
    GetSize,
)]
#[repr(C)]
pub struct Il2CppCodeGenModule {
    pub module_name: PrimitivePointer<u8>,
    #[versioned_struct(native_integer)]
    pub method_pointer_count: u32,
    pub method_pointers: Pointer<Il2CppMethodPointer>,
    #[versioned_struct(native_integer)]
    #[version_condition(equal_to = "24.5")]
    #[version_condition(greater_than = "27.1")]
    pub adjustor_thunks_count: u32,
    #[version_condition(equal_to = "24.5")]
    #[version_condition(greater_than = "27.1")]
    pub adjustor_thunks: Pointer<Il2CppTokenAdjustorThunkPair>,
    pub invoker_indices: PrimitivePointer<i32>,
    #[versioned_struct(native_integer)]
    pub reverse_p_invoke_wrapper_count: u32,
    pub reverse_p_invoke_wrapper_indices: Pointer<Il2CppTokenIndexMethodTuple>,
    #[versioned_struct(native_integer)]
    pub rgctx_ranges_count: u32,
    pub rgctx_ranges: Pointer<Il2CppTokenRangePair>,
    #[versioned_struct(native_integer)]
    pub rgctxs_count: u32,
    pub rgctxs: Pointer<Il2CppRgctxDefinition>,
    pub debugger_metadata: PrimitivePointer<u8>,
    #[version_condition(greater_than = "27.0", less_than = "27.2")]
    pub custom_attribute_cache_generator: Pointer<Il2CppMethodPointer>,
    #[version_condition(greater_than = "27.0")]
    pub module_initializer: Il2CppMethodPointer,
    #[version_condition(greater_than = "27.0")]
    pub static_constructor_type_indices: PrimitivePointer<i32>,
    #[version_condition(greater_than = "27.0")]
    pub metadata_registration: PrimitivePointer<u8>,
    #[version_condition(greater_than = "27.0")]
    pub code_registration: PrimitivePointer<u8>,
}
