use std::{collections::HashMap, path::PathBuf};

use elf_reader::{Elf, ElfClass};
use get_size2::GetSize;
use metadata_struct::{
    Il2CppCodeGenModule, Il2CppCodeRegistration, Il2CppGenericInst,
    Il2CppGenericMethodFunctionsDefinitions, Il2CppGenericParameter, Il2CppMetadataRegistration,
    Il2CppMethodSpec, Il2CppType, Il2CppTypeDefinition, Il2CppTypeDefinitionSizes,
};
use versioned_serialization::{MetadataVersion, StructVersion, VersionedReadable};

use crate::{Metadata, metadata::MetadataError};

#[derive(Debug, thiserror::Error)]
pub enum Il2CppBinaryError {
    #[error("Metadata error: {0}")]
    MetadataError(#[from] MetadataError),
    #[error("ELF error: {0}")]
    ElfError(#[from] elf_reader::ElfError),
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    #[error("{0}")]
    NotSupportedException(String),
}

#[derive(Debug, Clone, GetSize)]
pub struct Il2CppBinary {
    pub version: StructVersion,
    pub image: Elf,
    pub metadata: Metadata,

    code_registration: Il2CppCodeRegistration,
    metadata_registration: Il2CppMetadataRegistration,
    code_registration_pointer: u64,
    metadata_registration_pointer: u64,

    /// Only for <=v24.1
    global_method_pointers: Vec<u64>,

    /// Only for >=v24.2
    module_method_pointers: HashMap<Il2CppCodeGenModule, Vec<u64>>,

    /// Only for >=v24.2. In earlier versions, invoker indices are stored in Il2CppMethodDefinition in the metadata file
    /// public Dictionary<Il2CppCodeGenModule, ImmutableArray<int>> MethodInvokerIndices { get; set; } = new();
    method_invoker_indices: HashMap<Il2CppCodeGenModule, Vec<i32>>,

    /// NOTE: In versions <21 and earlier releases of v21, use FieldOffsets:
    /// global field index => field offset
    /// In versions >=22 and later releases of v21, use FieldOffsetPointers:
    /// type index => RVA in image where the list of field offsets for the type start (4 bytes per field)

    /// Negative field offsets from start of each function
    /// public ImmutableArray<uint> FieldOffsets { get; private set; }
    field_offsets: Vec<u32>,

    /// Pointers to field offsets
    field_offset_pointers: Vec<u64>,

    /// Generated functions which call constructors on custom attributes
    /// Only for < 27
    custom_attribute_generators: Vec<u64>,

    /// IL2CPP-generated functions which implement MethodBase.Invoke with a unique signature per invoker, defined in Il2CppInvokerTable.cpp
    /// One invoker specifies a return type and argument list. Multiple methods with the same signature can be invoked with the same invoker
    method_invoke_pointers: Vec<u64>,

    /// Version 16 and below: method references for vtable
    vtable_method_references: Vec<u32>,

    /// Generic method specs for vtables
    method_specs: Vec<Il2CppMethodSpec>,

    /// List of run-time concrete generic class and method signatures
    generic_instances: Vec<Il2CppGenericInst>,

    /// List of constructed generic method function pointers corresponding to each possible method instantiation
    generic_method_pointers: HashMap<Il2CppMethodSpec, u64>,

    /// List of invoker pointers for concrete generic methods from MethodSpecs (as above)
    generic_method_invoker_indices: HashMap<Il2CppMethodSpec, i32>,

    /// Every type reference (TypeRef) sorted by index
    type_references: Vec<Il2CppType>,

    /// Every type reference index sorted by virtual address
    type_reference_indices_by_address: HashMap<u64, usize>,

    /// From v24.2 onwards, this structure is stored for each module (image)
    /// One assembly may contain multiple modules
    modules: HashMap<String, Il2CppCodeGenModule>,

    // public ImmutableArray<Il2CppTypeDefinitionSizes> TypeDefinitionSizes { get; private set; }
    type_definition_sizes: Vec<Il2CppTypeDefinitionSizes>,

    code_gen_module_pointers: HashMap<String, u64>,
}

impl Il2CppBinary {
    pub fn load_from_file(il2cpp_path: &PathBuf, metadata_path: &PathBuf) -> eyre::Result<Self> {
        let metadata = Metadata::load_from_file(metadata_path)?;
        tracing::info!("Detected metadata version: {}", metadata.version);

        let mut image = Elf::from_file(il2cpp_path)?;
        image.set_version(&metadata.version);
        image.parse_dynamic_and_symtab()?;
        image.apply_relocations_to_image(Some(0x0))?;

        let code_registration = Il2CppCodeRegistration::default();
        let metadata_registration = Il2CppMetadataRegistration::default();

        let mut instance = Self {
            version: metadata.version.clone(),
            image,
            metadata,
            code_registration,
            metadata_registration,
            code_registration_pointer: 0,
            metadata_registration_pointer: 0,
            global_method_pointers: Vec::new(),
            modules: HashMap::new(),
            code_gen_module_pointers: HashMap::new(),
            module_method_pointers: HashMap::new(),
            method_invoker_indices: HashMap::new(),
            field_offsets: Vec::new(),
            field_offset_pointers: Vec::new(),
            type_references: Vec::new(),
            type_reference_indices_by_address: HashMap::new(),
            custom_attribute_generators: Vec::new(),
            method_invoke_pointers: Vec::new(),
            vtable_method_references: Vec::new(),
            method_specs: Vec::new(),
            generic_instances: Vec::new(),
            generic_method_invoker_indices: HashMap::new(),
            generic_method_pointers: HashMap::new(),
            type_definition_sizes: Vec::new(),
        };

        instance.find_registration_structs()?;

        Ok(instance)
    }

    fn find_registration_structs(&mut self) -> Result<bool, Il2CppBinaryError> {
        let (code_registration, metadata_registration) = self.image_scan();

        self.prepare_metadata(code_registration, metadata_registration)?;

        Ok(true)
    }

    fn prepare_metadata(
        &mut self,
        code_registration: u64,
        metadata_registration: u64,
    ) -> Result<(), Il2CppBinaryError> {
        self.code_registration_pointer = code_registration;
        self.metadata_registration_pointer = metadata_registration;

        tracing::info!(
            "CodeRegistration struct found at 0x{:X} (file offset 0x{:X})",
            if self.image.class == ElfClass::Elf32 {
                code_registration & 0xffff_ffff
            } else {
                code_registration
            },
            self.image.map_vatr(code_registration)?
        );
        tracing::info!(
            "MetadataRegistration struct found at 0x{:X} (file offset 0x{:X})",
            if self.image.class == ElfClass::Elf32 {
                metadata_registration & 0xffff_ffff
            } else {
                metadata_registration
            },
            self.image.map_vatr(metadata_registration)?
        );

        // Root structures from which we find everything else
        self.code_registration = self.image.read_mapped_versioned_object(code_registration)?;
        self.metadata_registration = self
            .image
            .read_mapped_versioned_object(metadata_registration)?;

        tracing::info!(
            "Analyzing IL2CPP data for {}/{} image",
            self.image.format,
            self.image.machine
        );

        if self.metadata.types.len() != self.metadata_registration.type_definitions_sizes_count as usize
            || self.code_registration.reverse_p_invoke_wrapper_count > 0x10000
            // L-NOTE: These below boundaries have been updated already as some games
            // have reached these limits during normal use. Maybe we should just remove them
            // at this point?
            || self.code_registration.unresolved_virtual_call_count > 0x8000  // >= 22
            || self.code_registration.interop_data_count > 0x2000  // >= 23
            || (self.image.version <= MetadataVersion::V241 && self.code_registration.invoker_pointers_count > self.code_registration.method_pointers_count)
        {
            tracing::warn!("IL2CPP data validation failed");
            return Err(Il2CppBinaryError::NotSupportedException(
                "Metadata type definitions size mismatch".into(),
            ));
        }

        // The global method pointer list was deprecated in v24.2 in favour of Il2CppCodeGenModule
        if self.image.version <= MetadataVersion::V241 {
            self.global_method_pointers = self.image.read_mapped_uword_array(
                self.code_registration.method_pointers.pointer_value(),
                self.code_registration.method_pointers_count as usize,
            )?;
            tracing::info!(
                "Read {} global method pointers",
                self.global_method_pointers.len()
            );
        }

        // After v24 method pointers and RGCTX data were stored in Il2CppCodeGenModules
        if self.image.version >= MetadataVersion::V242 {
            // In v24.3, windowsRuntimeFactoryTable collides with codeGenModules. So far no samples have had windowsRuntimeFactoryCount > 0;
            // if this changes we'll have to get smarter about disambiguating these two.
            if self.code_registration.code_gen_modules_count == 0 {
                self.image.version = MetadataVersion::V243;
                self.code_registration =
                    self.image.read_mapped_versioned_object(code_registration)?;
            }

            // Array of pointers to Il2CppCodeGenModule
            // var codeGenModulePointers = Image.ReadMappedUWordArray(CodeRegistration.CodeGenModules, (int) CodeRegistration.CodeGenModulesCount);
            // var modules = Image.ReadMappedVersionedObjectPointerArray<Il2CppCodeGenModule>(CodeRegistration.CodeGenModules, (int) CodeRegistration.CodeGenModulesCount);
            let code_gen_module_pointers = self.image.read_mapped_uword_array(
                self.code_registration.code_gen_modules.pointer_value(),
                self.code_registration.code_gen_modules_count as usize,
            )?;
            let modules = self
                .image
                .read_mapped_versioned_object_pointer_array::<Il2CppCodeGenModule>(
                    self.code_registration.code_gen_modules.pointer_value(),
                    self.code_registration.code_gen_modules_count as usize,
                )?;

            for (module, pointer) in modules.into_iter().zip(code_gen_module_pointers) {
                let name = self
                    .image
                    .read_mapped_null_terminated_string(module.module_name.pointer_value())?;
                self.modules.insert(name.clone(), module.clone());
                self.code_gen_module_pointers.insert(name, pointer);

                // Read method pointers
                // If a module contains only interfaces, abstract methods and/or non-concrete generic methods,
                // the entire method pointer array will be NULL values, causing the methodPointer to be mapped to .bss
                // and therefore out of scope of the binary image
                let method_pointers = match self.image.read_mapped_uword_array(
                    module.method_pointers.pointer_value(),
                    module.method_pointer_count as usize,
                ) {
                    Ok(pointers) => pointers,
                    Err(_) => vec![0; module.method_pointer_count as usize],
                };
                self.module_method_pointers
                    .insert(module.clone(), method_pointers);

                // Read method invoker pointer indices - one per method
                let invoker_indices = match self.image.read_mapped_primitive_array::<i32>(
                    module.invoker_indices.pointer_value(),
                    module.method_pointer_count as usize,
                ) {
                    Ok(indices) => indices,
                    Err(_) => vec![0; module.method_pointer_count as usize],
                };
                self.method_invoker_indices.insert(module, invoker_indices);
            }
        }

        // Field offset data. Metadata <=21.x uses a value-type array; >=21.x uses a pointer array

        // Versions from 22 onwards use an array of pointers in Binary.FieldOffsetData
        let mut field_offsets_are_pointers = self.image.version >= MetadataVersion::V220;

        // Some variants of 21 also use an array of pointers
        if self.image.version == MetadataVersion::V210 {
            let field_test = self.image.read_mapped_word_array(
                self.metadata_registration.field_offsets.pointer_value(),
                6,
            )?;
            field_offsets_are_pointers = field_test[0] == 0
                && field_test[1] == 0
                && field_test[2] == 0
                && field_test[3] == 0
                && field_test[4] == 0
                && field_test[5] > 0;
        }

        // All older versions use values directly in the array
        if !field_offsets_are_pointers {
            self.field_offsets = self.image.read_mapped_primitive_array::<u32>(
                self.metadata_registration.field_offsets.pointer_value(),
                self.metadata_registration.field_offsets_count as usize,
            )?;
        } else {
            self.field_offset_pointers = self.image.read_mapped_word_array(
                self.metadata_registration.field_offsets.pointer_value(),
                self.metadata_registration.field_offsets_count as usize,
            )?;
        }

        // Type references (pointer array)
        let type_ref_pointers = self.image.read_mapped_uword_array(
            self.metadata_registration.types.pointer_value(),
            self.metadata_registration.types_count as usize,
        )?;
        self.type_reference_indices_by_address = type_ref_pointers
            .iter()
            .enumerate()
            .map(|(i, &a)| (a, i))
            .collect();

        self.type_references = self
            .image
            .read_mapped_versioned_object_pointer_array::<Il2CppType>(
                self.metadata_registration.types.pointer_value(),
                self.metadata_registration.types_count as usize,
            )?;

        if self.type_references.iter().any(|x| {
            x.get_type().is_type_definition_enum()
                && (x.data.get_klass_index()) >= self.metadata.types.len()
        }) {
            // This is a memory-dumped binary.
            // We need to fix the remapped type indices from their pointer form back to the indices.
            let mut base_definition_ptr = u64::MAX;
            let mut base_generic_ptr = u64::MAX;

            for entry in self.type_references.iter() {
                if entry.get_type().is_type_definition_enum() {
                    base_definition_ptr =
                        base_definition_ptr.min(entry.data.get_klass_index().0 as u64);
                } else if entry.get_type().is_generic_parameter_enum() {
                    base_generic_ptr = base_generic_ptr
                        .min(entry.data.get_generic_parameter_handle().pointer_value());
                }
            }

            let definition_size =
                Il2CppTypeDefinition::size(&self.image.version, self.image.is_32bit);
            let generic_parameter_size =
                Il2CppGenericParameter::size(&self.image.version, self.image.is_32bit);

            let mut type_references2 = Vec::with_capacity(self.type_references.len());
            for i in 0..self.type_references.len() {
                let mut r#type = self.type_references[i].clone();
                if r#type.get_type().is_type_definition_enum() {
                    if r#type.data.get_type().pointer_value() >= base_definition_ptr {
                        let new_index = (r#type.data.get_klass_index().0 as u64
                            - base_definition_ptr)
                            / (definition_size as u64);
                        r#type.data.value = new_index;
                    }

                    assert!((self.metadata.types.len() as i32) > r#type.data.get_klass_index().0);
                } else if r#type.get_type().is_generic_parameter_enum() {
                    if r#type.data.get_type().pointer_value() >= base_generic_ptr {
                        let new_index = (r#type.data.get_type().pointer_value() - base_generic_ptr)
                            / (generic_parameter_size as u64);
                        r#type.data.value = new_index;
                    }

                    debug_assert!(
                        (self.metadata.generic_parameters.len() as i32)
                            > r#type.data.get_klass_index().0
                    );
                }

                debug_assert!(r#type.data.value as i64 >= 0);
                type_references2.push(r#type);
            }
            self.type_references = type_references2;
        }

        // Custom attribute constructors (function pointers)
        // This is managed in Il2CppInspector for metadata >= 27
        if self.image.version < MetadataVersion::V270 {
            self.custom_attribute_generators = self.image.read_mapped_uword_array(
                self.code_registration
                    .custom_attribute_generators
                    .pointer_value(),
                self.code_registration.custom_attribute_count as usize,
            )?;
        }

        // Method.Invoke function pointers
        self.method_invoke_pointers = self.image.read_mapped_uword_array(
            self.code_registration.invoker_pointers.pointer_value(),
            self.code_registration.invoker_pointers_count as usize,
        )?;

        // TODO: Function pointers as shown below
        // reversePInvokeWrappers
        // <=22: delegateWrappersFromManagedToNative, marshalingFunctions
        // >=21 <=22: ccwMarshalingFunctions
        // >=22: unresolvedVirtualCallPointers
        // >=23: interopData

        if self.image.version < MetadataVersion::V190 {
            self.vtable_method_references = self.image.read_mapped_primitive_array::<u32>(
                self.metadata_registration.method_references.pointer_value(),
                self.metadata_registration.method_references_count as usize,
            )?;
        }

        // Generic type and method specs (open and closed constructed types)
        self.method_specs = self.image.read_mapped_versioned_object_array(
            self.metadata_registration.method_specs.pointer_value(),
            self.metadata_registration.method_specs_count as usize,
        )?;

        // Concrete generic class and method signatures
        self.generic_instances = self.image.read_mapped_versioned_object_pointer_array(
            self.metadata_registration.generic_insts.pointer_value(),
            self.metadata_registration.generic_insts_count as usize,
        )?;

        // Concrete generic method pointers
        let generic_method_pointers = self.image.read_mapped_uword_array(
            self.code_registration
                .generic_method_pointers
                .pointer_value(),
            self.code_registration.generic_method_pointers_count as usize,
        )?;
        let generic_method_table = self
            .image
            .read_mapped_versioned_object_array::<Il2CppGenericMethodFunctionsDefinitions>(
                self.metadata_registration
                    .generic_method_table
                    .pointer_value(),
                self.metadata_registration.generic_method_table_count as usize,
            )?;

        for table_entry in generic_method_table {
            self.generic_method_pointers.insert(
                self.method_specs[table_entry.generic_method_index as usize].clone(),
                generic_method_pointers[table_entry.indices.method_index.0 as usize],
            );
            self.generic_method_invoker_indices.insert(
                self.method_specs[table_entry.generic_method_index as usize].clone(),
                table_entry.indices.invoker_index.0,
            );
        }

        self.type_definition_sizes = self.image.read_mapped_versioned_object_pointer_array(
            self.metadata_registration
                .type_definitions_sizes
                .pointer_value(),
            self.metadata_registration.type_definitions_sizes_count as usize,
        )?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_il2cpp_binary() {
        let il2cpp_path = test_utils::workspace_test_file("libil2cpp.so");
        let metadata_path = test_utils::workspace_test_file("global-metadata.dat");
        let binary = Il2CppBinary::load_from_file(&il2cpp_path, &metadata_path);
        assert!(binary.is_ok());
        let binary = binary.unwrap();
        assert_eq!(binary.version, MetadataVersion::V290);
        assert_eq!(binary.image.version, MetadataVersion::V290);
        assert_eq!(
            *binary.image.reader.metadata_version(),
            MetadataVersion::V290
        );

        assert_eq!(binary.code_registration_pointer, 0x912C018);
        assert_eq!(binary.metadata_registration_pointer, 0x93CE8F0);
    }
}
