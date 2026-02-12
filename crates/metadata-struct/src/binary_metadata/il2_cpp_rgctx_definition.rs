use get_size2::GetSize;
use num_traits::FromPrimitive;
use versioned_serialization::{Pointer, PrimitivePointer, VersionedStruct};

use crate::{Il2CppRgctxConstrainedData, Il2CppRgctxDataType, Il2CppRgctxDefinitionData};

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppRgctxDefinition {
    #[versioned_struct(enum_type, native_integer)]
    pub r#type: Il2CppRgctxDataType,
    pub data: PrimitivePointer<u8>,
}

impl Il2CppRgctxDefinition {
    pub fn definition(&self) -> Pointer<Il2CppRgctxDefinitionData> {
        self.data.pointer_value().into()
    }

    pub fn constrained(&self) -> Pointer<Il2CppRgctxConstrainedData> {
        self.data.pointer_value().into()
    }
}
