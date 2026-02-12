use get_size2::GetSize;
use versioned_serialization::{Pointer, PrimitivePointer, VersionedStruct};

use crate::{
    Il2CppGenericClass, Il2CppGenericInst, Il2CppGenericMethodFunctionsDefinitions,
    Il2CppMetadataUsage, Il2CppMethodSpec, Il2CppType, Il2CppTypeDefinitionSizes,
};

type FieldIndex = i32;
type TypeDefinitionIndex = i32;

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppMetadataRegistration {
    #[versioned_struct(native_integer)]
    pub generic_classes_count: i32,
    pub generic_classes: Pointer<Pointer<Il2CppGenericClass>>,
    #[versioned_struct(native_integer)]
    pub generic_insts_count: i32,
    pub generic_insts: Pointer<Pointer<Il2CppGenericInst>>,
    #[versioned_struct(native_integer)]
    pub generic_method_table_count: i32,
    pub generic_method_table: Pointer<Il2CppGenericMethodFunctionsDefinitions>,
    #[versioned_struct(native_integer)]
    pub types_count: i32,
    pub types: Pointer<Pointer<Il2CppType>>,
    #[versioned_struct(native_integer)]
    pub method_specs_count: i32,
    pub method_specs: Pointer<Il2CppMethodSpec>,
    #[versioned_struct(native_integer)]
    #[version_condition(less_than = "16.0")]
    pub method_references_count: i32,
    #[version_condition(less_than = "16.0")]
    pub method_references: PrimitivePointer<PrimitivePointer<u32>>,
    #[versioned_struct(native_integer)]
    pub field_offsets_count: FieldIndex,
    pub field_offsets: PrimitivePointer<PrimitivePointer<i32>>,
    #[versioned_struct(native_integer)]
    pub type_definitions_sizes_count: TypeDefinitionIndex,
    pub type_definitions_sizes: Pointer<Pointer<Il2CppTypeDefinitionSizes>>,
    #[versioned_struct(native_integer)]
    #[version_condition(greater_than = "19.0")]
    pub metadata_usages_count: u64,
    #[version_condition(greater_than = "19.0")]
    pub metadata_usages: Pointer<Pointer<Il2CppMetadataUsage>>,
}

#[cfg(test)]
mod tests {
    use versioned_serialization::{MetadataVersion, VersionedReadable};

    use crate::Il2CppMetadataRegistration;

    #[test]
    fn test_size() {
        let size = Il2CppMetadataRegistration::size(&MetadataVersion::V290, false);
        println!("Il2CppMetadataRegistration size: {}", size);
    }
}
