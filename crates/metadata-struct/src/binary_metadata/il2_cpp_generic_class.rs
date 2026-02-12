use get_size2::GetSize;
use versioned_serialization::{Pointer, PrimitivePointer, VersionedStruct};

use crate::{Il2CppGenericContext, Il2CppType};

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppGenericClass {
    #[versioned_struct(native_integer)]
    #[version_condition(less_than = "24.5")]
    pub type_definition_index: i32,
    #[version_condition(greater_than = "27.0")]
    pub r#type: Pointer<Il2CppType>,
    pub context: Il2CppGenericContext,
    pub cached_class: PrimitivePointer<u8>,
}
