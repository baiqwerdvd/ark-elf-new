use get_size2::GetSize;
use versioned_serialization::{Pointer, VersionedStruct};

use crate::{
    Il2CppCodeGenModule, Il2CppGuid, Il2CppInteropData, Il2CppMethodPointer,
    Il2CppWindowsRuntimeFactoryTableEntry,
};

type InvokerMethod = Il2CppMethodPointer;

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppCodeRegistration {
    #[versioned_struct(native_integer)]
    #[version_condition(less_than = "24.1")]
    pub method_pointers_count: u32,
    #[version_condition(less_than = "24.1")]
    pub method_pointers: Pointer<Il2CppMethodPointer>,
    #[versioned_struct(native_integer)]
    pub reverse_p_invoke_wrapper_count: u32,
    pub reverse_p_invoke_wrappers: Pointer<Il2CppMethodPointer>,
    #[versioned_struct(native_integer)]
    #[version_condition(less_than = "22.0")]
    pub delegate_wrappers_from_managed_to_native_count: u32,
    #[version_condition(less_than = "22.0")]
    pub delegate_wrappers_from_managed_to_native: Pointer<Il2CppMethodPointer>,
    #[versioned_struct(native_integer)]
    #[version_condition(less_than = "22.0")]
    pub marshaling_functions_count: u32,
    #[version_condition(less_than = "22.0")]
    pub marshaling_functions: Pointer<Il2CppMethodPointer>,
    #[versioned_struct(native_integer)]
    #[version_condition(greater_than = "21.0", less_than = "22.0")]
    pub ccw_marshaling_functions_count: u32,
    #[version_condition(greater_than = "21.0", less_than = "22.0")]
    pub ccw_marshaling_functions: Pointer<Il2CppMethodPointer>,
    #[versioned_struct(native_integer)]
    pub generic_method_pointers_count: u32,
    pub generic_method_pointers: Pointer<Il2CppMethodPointer>,
    #[version_condition(equal_to = "24.5")]
    #[version_condition(greater_than = "27.1")]
    pub generic_adjustor_thunks: Pointer<Il2CppMethodPointer>,
    #[versioned_struct(native_integer)]
    pub invoker_pointers_count: u32,
    pub invoker_pointers: Pointer<InvokerMethod>,
    #[versioned_struct(native_integer)]
    #[version_condition(less_than = "24.5")]
    pub custom_attribute_count: i32,
    #[version_condition(less_than = "24.5")]
    pub custom_attribute_generators: Pointer<Il2CppMethodPointer>,
    #[versioned_struct(native_integer)]
    #[version_condition(greater_than = "21.0", less_than = "22.0")]
    pub guid_count: i32,
    #[version_condition(greater_than = "21.0", less_than = "22.0")]
    pub guids: Pointer<Il2CppGuid>,
    #[versioned_struct(native_integer)]
    #[version_condition(greater_than = "22.0", less_than = "27.2")]
    #[version_condition(equal_to = "29.0")]
    #[version_condition(equal_to = "31.0")]
    pub unresolved_virtual_call_count: i32,
    #[versioned_struct(native_integer)]
    #[version_condition(
        equal_to = "29.0",
        including_tag = "2022",
        equal_to = "31.0",
        including_tag = "2022"
    )]
    #[version_condition(
        equal_to = "29.0",
        including_tag = "2023",
        equal_to = "31.0",
        including_tag = "2023"
    )]
    #[version_condition(greater_than = "35.0")]
    pub unresolved_indirect_call_count: u32,
    #[version_condition(greater_than = "22.0")]
    pub unresolved_virtual_call_pointers: Pointer<Il2CppMethodPointer>,
    #[version_condition(
        equal_to = "29.0",
        including_tag = "2022",
        equal_to = "31.0",
        including_tag = "2022"
    )]
    #[version_condition(
        equal_to = "29.0",
        including_tag = "2023",
        equal_to = "31.0",
        including_tag = "2023"
    )]
    #[version_condition(greater_than = "35.0")]
    pub unresolved_instance_call_wrappers: Pointer<Il2CppMethodPointer>,
    #[version_condition(
        equal_to = "29.0",
        including_tag = "2022",
        equal_to = "31.0",
        including_tag = "2022"
    )]
    #[version_condition(
        equal_to = "29.0",
        including_tag = "2023",
        equal_to = "31.0",
        including_tag = "2023"
    )]
    #[version_condition(greater_than = "35.0")]
    pub unresolved_static_call_pointers: Pointer<Il2CppMethodPointer>,
    #[versioned_struct(native_integer)]
    #[version_condition(greater_than = "23.0")]
    pub interop_data_count: u32,
    #[version_condition(greater_than = "23.0")]
    pub interop_data: Pointer<Il2CppInteropData>,
    #[versioned_struct(native_integer)]
    #[version_condition(greater_than = "24.3")]
    pub windows_runtime_factory_count: u32,
    #[version_condition(greater_than = "24.3")]
    pub windows_runtime_factory_table: Pointer<Il2CppWindowsRuntimeFactoryTableEntry>,
    #[versioned_struct(native_integer)]
    #[version_condition(greater_than = "24.2")]
    pub code_gen_modules_count: u32,
    #[version_condition(greater_than = "24.2")]
    pub code_gen_modules: Pointer<Pointer<Il2CppCodeGenModule>>,
}
