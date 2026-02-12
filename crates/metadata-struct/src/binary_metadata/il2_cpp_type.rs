use get_size2::GetSize;
use versioned_serialization::{MetadataVersion, Pointer, VersionedReadable};

use crate::{Il2CppGenericParameter, Il2CppTypeEnum, TypeDefinitionIndex};

type Il2CppMetadataGenericParameterHandle = Pointer<Il2CppGenericParameter>;

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct DataUnion {
    pub value: u64,
}

impl VersionedReadable for DataUnion {
    fn read(
        reader: &mut versioned_serialization::BinaryReader,
        _version: &versioned_serialization::StructVersion,
    ) -> Result<Self, versioned_serialization::BinaryReaderError> {
        let value = reader.read_nuint()?;
        Ok(DataUnion { value })
    }

    fn size(_version: &versioned_serialization::StructVersion, is32bit: bool) -> usize {
        if is32bit { 4 } else { 8 }
    }
}

impl DataUnion {
    pub fn get_klass_index(&self) -> TypeDefinitionIndex {
        TypeDefinitionIndex(self.value as i32)
    }

    pub fn get_generic_parameter_handle(&self) -> Il2CppMetadataGenericParameterHandle {
        Il2CppMetadataGenericParameterHandle::new(self.value)
    }

    pub fn get_type(&self) -> Pointer<Il2CppType> {
        Pointer::new(self.value)
    }
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppType {
    pub data: DataUnion,
    value: u32,
}

impl VersionedReadable for Il2CppType {
    fn read(
        reader: &mut versioned_serialization::BinaryReader,
        version: &versioned_serialization::StructVersion,
    ) -> Result<Self, versioned_serialization::BinaryReaderError> {
        let data = DataUnion::read(reader, version)?;
        let mut value = reader.read_u32()?;

        if MetadataVersion::V272 > *version {
            let num_modifiers = (value >> 24) & 0b111111;

            if num_modifiers > 31 {
                return Err(versioned_serialization::BinaryReaderError::Custom(
                    "Versions pre-27.2 with a type having more than 31 modifiers are not supported yet".to_string(),
                ));
            }

            value = (value & 0xFFFFFF) // Attributes + Type
                | ((num_modifiers) << 24) // 5 Bits for the modifiers
                | (((value >> 30) & 1) << 29) // Shifted ByRef
                | (((value >> 31) & 1) << 30); // Shifted Pinned
        }

        Ok(Il2CppType { data, value })
    }

    fn size(version: &versioned_serialization::StructVersion, is32bit: bool) -> usize {
        DataUnion::size(version, is32bit) + 4
    }
}

impl Il2CppType {
    #[allow(dead_code)]
    fn set_type(&mut self, value: Il2CppTypeEnum) {
        self.value = (self.value & 0xFF00FFFF) | ((value as u32) << 16);
    }

    pub fn get_type(&self) -> Il2CppTypeEnum {
        Il2CppTypeEnum::from_u8(((self.value >> 16) & 0b11111111) as u8)
            .expect("Invalid Il2CppTypeEnum value")
    }
}
