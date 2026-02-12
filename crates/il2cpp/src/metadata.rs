use std::path::PathBuf;

use bytes::Bytes;
use get_size2::GetSize;
use metadata_struct::{
    Il2CppAssemblyDefinition, Il2CppCustomAttributeDataRange, Il2CppCustomAttributeTypeRange,
    Il2CppEventDefinition, Il2CppFieldDefaultValue, Il2CppFieldDefinition, Il2CppFieldRef,
    Il2CppGenericContainer, Il2CppGenericParameter, Il2CppGlobalMetadataHeader,
    Il2CppImageDefinition, Il2CppInterfaceOffsetPair, Il2CppMetadataUsageList,
    Il2CppMetadataUsagePair, Il2CppMethodDefinition, Il2CppParameterDefaultValue,
    Il2CppParameterDefinition, Il2CppPropertyDefinition, Il2CppSectionMetadata,
    Il2CppStringLiteral, Il2CppTypeDefinition,
};
use versioned_serialization::{
    BinaryReader, BinaryReaderError, MetadataVersion, StructVersion, VersionedReadable,
};

#[derive(Debug, thiserror::Error)]
pub enum MetadataError {
    #[error("Invalid metadata header")]
    InvalidHeader,
    #[error("Unsupported metadata version")]
    UnsupportedVersion,
    #[error("Failed to read metadata: {0}")]
    ReadError(#[from] BinaryReaderError),
    #[error("Could not verify the integrity of the metadata file image list")]
    ImageListIntegrityError,
    #[error("Failed to read metadata from file")]
    ReadIOError(#[from] std::io::Error),
}

#[derive(Debug, Default, Clone, GetSize)]
pub struct Metadata {
    pub version: StructVersion,
    pub header: Il2CppGlobalMetadataHeader,

    pub images: Vec<Il2CppImageDefinition>,
    pub types: Vec<Il2CppTypeDefinition>,
    pub methods: Vec<Il2CppMethodDefinition>,
    pub params: Vec<Il2CppParameterDefinition>,
    pub fields: Vec<Il2CppFieldDefinition>,
    pub field_default_values: Vec<Il2CppFieldDefaultValue>,
    pub properties: Vec<Il2CppPropertyDefinition>,
    pub events: Vec<Il2CppEventDefinition>,
    pub interface_usage_indices: Vec<i32>,
    pub nested_type_indices: Vec<i32>,
    pub generic_containers: Vec<Il2CppGenericContainer>,
    pub generic_parameters: Vec<Il2CppGenericParameter>,
    pub generic_constraint_indices: Vec<i32>,
    pub interface_offsets: Vec<Il2CppInterfaceOffsetPair>,
    pub vtable_method_indices: Vec<u32>,
    pub assemblies: Vec<Il2CppAssemblyDefinition>,
    pub parameter_default_values: Vec<Il2CppParameterDefaultValue>,
    pub metadata_usage_lists: Vec<Il2CppMetadataUsageList>,
    pub metadata_usage_pairs: Vec<Il2CppMetadataUsagePair>,
    pub field_refs: Vec<Il2CppFieldRef>,
    pub attribute_type_indices: Vec<i32>,
    pub attribute_type_ranges: Vec<Il2CppCustomAttributeTypeRange>,
    pub attribute_data_ranges: Vec<Il2CppCustomAttributeDataRange>,

    pub strings: Vec<String>,
    pub string_literals: Vec<String>,
}

impl Metadata {
    pub fn load_from_file(path: &PathBuf) -> Result<Self, MetadataError> {
        let data = Bytes::from(std::fs::read(path)?);
        Self::new(&data)
    }

    pub fn new(data: &Bytes) -> Result<Self, MetadataError> {
        let mut reader = BinaryReader::new(data.clone(), true, false);

        let mut metadata = Metadata::default();
        metadata.initialize(&mut reader)?;
        Ok(metadata)
    }

    fn initialize(&mut self, reader: &mut BinaryReader) -> Result<(), MetadataError> {
        let header: Il2CppGlobalMetadataHeader = reader.read_versioned_object(0)?;
        if !header.is_valid() {
            return Err(MetadataError::InvalidHeader);
        }

        let version = StructVersion::new(header.version, 0, None);
        reader.set_metadata_version(&version);
        self.version = version.clone();

        let header: Il2CppGlobalMetadataHeader = reader.read_versioned_object(0)?;

        if version >= MetadataVersion::V160 {
            self.images = Self::read_metadata_array::<Il2CppImageDefinition>(
                reader,
                header.images_offset,
                header.images_size,
                &header.images,
            )?;
        }

        if version >= MetadataVersion::V190
            && self.images.iter().any(|x| x.token != 1)
            && version == MetadataVersion::V240
        {
            let version = MetadataVersion::V241;
            reader.set_metadata_version(&version);

            self.images = Self::read_metadata_array::<Il2CppImageDefinition>(
                reader,
                header.images_offset,
                header.images_size,
                &header.images,
            )?;

            if self.images.iter().any(|x| x.token != 1) {
                return Err(MetadataError::ImageListIntegrityError);
            }
        }

        self.types = Self::read_metadata_array::<Il2CppTypeDefinition>(
            reader,
            header.type_definitions_offset,
            header.type_definitions_size,
            &header.type_definitions,
        )?;

        self.methods = Self::read_metadata_array::<Il2CppMethodDefinition>(
            reader,
            header.methods_offset,
            header.methods_size,
            &header.methods,
        )?;

        self.params = Self::read_metadata_array::<Il2CppParameterDefinition>(
            reader,
            header.parameters_offset,
            header.parameters_size,
            &header.parameters,
        )?;

        self.fields = Self::read_metadata_array::<Il2CppFieldDefinition>(
            reader,
            header.fields_offset,
            header.fields_size,
            &header.fields,
        )?;

        self.field_default_values = Self::read_metadata_array::<Il2CppFieldDefaultValue>(
            reader,
            header.field_default_values_offset,
            header.field_default_values_size,
            &header.field_default_values,
        )?;

        self.properties = Self::read_metadata_array::<Il2CppPropertyDefinition>(
            reader,
            header.properties_offset,
            header.properties_size,
            &header.properties,
        )?;

        self.events = Self::read_metadata_array::<Il2CppEventDefinition>(
            reader,
            header.events_offset,
            header.events_size,
            &header.events,
        )?;

        self.interface_usage_indices = Self::read_metadata_primitive_array::<i32>(
            reader,
            header.interfaces_offset,
            header.interfaces_size,
            &header.interfaces,
        )?;

        self.nested_type_indices = Self::read_metadata_primitive_array::<i32>(
            reader,
            header.nested_types_offset,
            header.nested_types_size,
            &header.nested_types,
        )?;

        self.generic_containers = Self::read_metadata_array::<Il2CppGenericContainer>(
            reader,
            header.generic_containers_offset,
            header.generic_containers_size,
            &header.generic_containers,
        )?;

        self.generic_parameters = Self::read_metadata_array::<Il2CppGenericParameter>(
            reader,
            header.generic_parameters_offset,
            header.generic_parameters_size,
            &header.generic_parameters,
        )?;

        self.generic_constraint_indices = Self::read_metadata_primitive_array::<i32>(
            reader,
            header.generic_parameter_constraints_offset,
            header.generic_parameter_constraints_size,
            &header.generic_parameter_constraints,
        )?;

        self.interface_offsets = Self::read_metadata_array::<Il2CppInterfaceOffsetPair>(
            reader,
            header.interface_offsets_offset,
            header.interface_offsets_size,
            &header.interface_offsets,
        )?;

        self.vtable_method_indices = Self::read_metadata_primitive_array::<u32>(
            reader,
            header.vtable_methods_offset,
            header.vtable_methods_size,
            &header.vtable_methods,
        )?;

        if version >= MetadataVersion::V160 {
            let assembly_count =
                header.assemblies_size / Il2CppAssemblyDefinition::size(&version, false) as i32;
            let mut changed_assembly_def_struct = false;
            let mut version = version.clone();
            if (version == MetadataVersion::V241
                || version == MetadataVersion::V242
                || version == MetadataVersion::V243)
                && assembly_count < self.images.len() as i32
            {
                if version == MetadataVersion::V241 {
                    changed_assembly_def_struct = true;
                }

                version = MetadataVersion::V244;
                reader.set_metadata_version(&version);
            }

            self.assemblies = Self::read_metadata_array::<Il2CppAssemblyDefinition>(
                reader,
                header.assemblies_offset,
                header.assemblies_size,
                &header.assemblies,
            )?;

            if changed_assembly_def_struct {
                version = MetadataVersion::V241;
                reader.set_metadata_version(&version);
            }

            self.parameter_default_values = Self::read_metadata_array::<Il2CppParameterDefaultValue>(
                reader,
                header.parameter_default_values_offset,
                header.parameter_default_values_size,
                &header.parameter_default_values,
            )?;
        }

        if version >= MetadataVersion::V241 && version < MetadataVersion::V243 {
            self.metadata_usage_lists = Self::read_metadata_array::<Il2CppMetadataUsageList>(
                reader,
                header.metadata_usage_lists_offset,
                header.metadata_usage_lists_count,
                &Il2CppSectionMetadata::default(),
            )?;
            self.metadata_usage_pairs = Self::read_metadata_array::<Il2CppMetadataUsagePair>(
                reader,
                header.metadata_usage_pairs_offset,
                header.metadata_usage_pairs_count,
                &Il2CppSectionMetadata::default(),
            )?;
        }

        if version < MetadataVersion::V190 {
            self.field_refs = Self::read_metadata_array::<Il2CppFieldRef>(
                reader,
                header.field_refs_offset,
                header.field_refs_size,
                &Il2CppSectionMetadata::default(),
            )?;
        }

        if version >= MetadataVersion::V210 && version < MetadataVersion::V290 {
            self.attribute_type_indices = Self::read_metadata_array::<i32>(
                reader,
                header.attributes_types_offset,
                header.attributes_types_count,
                &Il2CppSectionMetadata::default(),
            )?;
            self.attribute_type_ranges = Self::read_metadata_array::<Il2CppCustomAttributeTypeRange>(
                reader,
                header.attributes_info_offset,
                header.attributes_info_count,
                &Il2CppSectionMetadata::default(),
            )?;
        }

        if version >= MetadataVersion::V290 {
            self.attribute_data_ranges = Self::read_metadata_array::<Il2CppCustomAttributeDataRange>(
                reader,
                header.attribute_data_range_offset,
                header.attribute_data_range_size,
                &Il2CppSectionMetadata::default(),
            )?;
        }

        // Get all metadata strings
        let mut position = header.string_offset;
        self.strings = vec![String::new(); header.string_size as usize];
        while position < header.string_offset + header.string_size {
            let string = reader.read_null_terminated_string(position as u32);
            let index = (position - header.string_offset) as usize;
            if index < self.strings.len() {
                self.strings[index] = string.clone();
            }
            position = reader.position() as i32;
        }

        // Get all string literals
        let mut string_literal_list = Self::read_metadata_array::<Il2CppStringLiteral>(
            reader,
            header.string_literal_offset,
            header.string_literal_size,
            &Il2CppSectionMetadata::default(),
        )?;

        string_literal_list.sort_by(|a, b| a.data_index.0.cmp(&b.data_index.0));

        let data_offset = if version >= MetadataVersion::V380 {
            header.string_literal_data.offset
        } else {
            header.string_literal_data_offset
        };

        if version >= MetadataVersion::V350 {
            self.string_literals = vec![String::new(); string_literal_list.len().saturating_sub(1)];
            for i in 0..string_literal_list.len().saturating_sub(1) {
                let current_string_data_index = string_literal_list[i].data_index.0;
                let next_string_data_index = string_literal_list[i + 1].data_index.0;
                let string_length = next_string_data_index - current_string_data_index;

                let s = reader.read_fixed_length_string(
                    data_offset + current_string_data_index,
                    string_length,
                );
                self.string_literals[i] = s;
            }
        } else {
            self.string_literals = vec![String::new(); string_literal_list.len()];
            for (i, item) in string_literal_list.iter().enumerate() {
                let s = reader
                    .read_fixed_length_string(data_offset + item.data_index.0, item.length as i32);
                self.string_literals[i] = s;
            }
        }

        Ok(())
    }

    fn read_metadata_array<T: VersionedReadable>(
        reader: &mut BinaryReader,
        old_offset: i32,
        old_size: i32,
        new_metadata: &Il2CppSectionMetadata,
    ) -> Result<Vec<T>, MetadataError> {
        let version = reader.metadata_version();
        let array = if *version >= MetadataVersion::V380 {
            reader
                .read_versioned_object_array::<T>(new_metadata.offset, new_metadata.count as usize)
        } else {
            reader.read_versioned_object_array::<T>(
                old_offset,
                old_size as usize / T::size(version, false),
            )
        }?;

        Ok(array)
    }

    fn read_metadata_primitive_array<T: VersionedReadable>(
        reader: &mut BinaryReader,
        old_offset: i32,
        old_size: i32,
        new_metadata: &Il2CppSectionMetadata,
    ) -> Result<Vec<T>, MetadataError> {
        let version = reader.metadata_version();
        let array = if *version >= MetadataVersion::V380 {
            reader.read_primitive_array::<T>(new_metadata.offset, new_metadata.count)
        } else {
            reader.read_primitive_array::<T>(old_offset, old_size / T::size(version, false) as i32)
        }?;

        Ok(array)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metadata_initialization() {
        let metadata_path = test_utils::workspace_test_file("global-metadata.dat");
        let data = match std::fs::read(metadata_path) {
            Ok(d) => d,
            Err(e) => panic!("Failed to read metadata file: {}", e),
        };
        let data = Bytes::from(data);

        let mut metadata = Metadata::new(&data).unwrap();

        insta::assert_yaml_snapshot!(metadata.header);
        assert_eq!(
            Il2CppGlobalMetadataHeader::size(&metadata.version, false) as i32,
            256
        );
        insta::assert_yaml_snapshot!(metadata.images);

        metadata
            .types
            .sort_by(|a, b| a.name_index.0.cmp(&b.name_index.0));
        insta::assert_yaml_snapshot!(metadata.types.first());
        insta::assert_yaml_snapshot!(metadata.types.last());

        metadata
            .methods
            .sort_by(|a, b| a.name_index.0.cmp(&b.name_index.0));
        insta::assert_yaml_snapshot!(metadata.methods.first());
        insta::assert_yaml_snapshot!(metadata.methods.last());

        metadata
            .params
            .sort_by(|a, b| a.name_index.0.cmp(&b.name_index.0));
        insta::assert_yaml_snapshot!(metadata.params.first());
        insta::assert_yaml_snapshot!(metadata.params.last());

        metadata
            .fields
            .sort_by(|a, b| a.name_index.0.cmp(&b.name_index.0));
        insta::assert_yaml_snapshot!(metadata.fields.first());
        insta::assert_yaml_snapshot!(metadata.fields.last());

        metadata
            .field_default_values
            .sort_by(|a, b| a.field_index.0.cmp(&b.field_index.0));
        insta::assert_yaml_snapshot!(metadata.field_default_values.first());
        insta::assert_yaml_snapshot!(metadata.field_default_values.last());

        metadata
            .properties
            .sort_by(|a, b| a.name_index.0.cmp(&b.name_index.0));
        insta::assert_yaml_snapshot!(metadata.properties.first());
        insta::assert_yaml_snapshot!(metadata.properties.last());

        metadata
            .events
            .sort_by(|a, b| a.name_index.0.cmp(&b.name_index.0));
        insta::assert_yaml_snapshot!(metadata.events.first());
        insta::assert_yaml_snapshot!(metadata.events.last());

        metadata.interface_usage_indices.sort();
        insta::assert_yaml_snapshot!(metadata.interface_usage_indices);

        metadata.nested_type_indices.sort();
        insta::assert_yaml_snapshot!(metadata.nested_type_indices);

        metadata
            .generic_containers
            .sort_by(|a, b| a.owner_index.cmp(&b.owner_index));
        insta::assert_yaml_snapshot!(metadata.generic_containers.first());
        insta::assert_yaml_snapshot!(metadata.generic_containers.last());

        metadata
            .generic_parameters
            .sort_by(|a, b| a.owner_index.0.cmp(&b.owner_index.0));
        insta::assert_yaml_snapshot!(metadata.generic_parameters.first());
        insta::assert_yaml_snapshot!(metadata.generic_parameters.last());

        metadata.generic_constraint_indices.sort();
        insta::assert_yaml_snapshot!(metadata.generic_constraint_indices);

        metadata
            .interface_offsets
            .sort_by(|a, b| a.interface_type_index.0.cmp(&b.interface_type_index.0));
        insta::assert_yaml_snapshot!(metadata.interface_offsets.first());
        insta::assert_yaml_snapshot!(metadata.interface_offsets.last());

        metadata.vtable_method_indices.sort();
        insta::assert_yaml_snapshot!(metadata.vtable_method_indices);

        metadata
            .assemblies
            .sort_by(|a, b| a.aname.name_index.0.cmp(&b.aname.name_index.0));
        insta::assert_yaml_snapshot!(metadata.assemblies.first());
        insta::assert_yaml_snapshot!(metadata.assemblies.last());

        metadata
            .parameter_default_values
            .sort_by(|a, b| a.parameter_index.0.cmp(&b.parameter_index.0));
        insta::assert_yaml_snapshot!(metadata.parameter_default_values.first());
        insta::assert_yaml_snapshot!(metadata.parameter_default_values.last());

        metadata
            .metadata_usage_lists
            .sort_by(|a, b| a.start.cmp(&b.start));
        insta::assert_yaml_snapshot!(metadata.metadata_usage_lists.first());
        insta::assert_yaml_snapshot!(metadata.metadata_usage_lists.last());

        metadata
            .metadata_usage_pairs
            .sort_by(|a, b| a.destination_index.cmp(&b.destination_index));
        insta::assert_yaml_snapshot!(metadata.metadata_usage_pairs.first());
        insta::assert_yaml_snapshot!(metadata.metadata_usage_pairs.last());

        metadata
            .field_refs
            .sort_by(|a, b| a.field_index.0.cmp(&b.field_index.0));
        insta::assert_yaml_snapshot!(metadata.field_refs.first());
        insta::assert_yaml_snapshot!(metadata.field_refs.last());

        metadata.attribute_type_indices.sort();
        insta::assert_yaml_snapshot!(metadata.attribute_type_indices);

        metadata
            .attribute_type_ranges
            .sort_by(|a, b| a.start.cmp(&b.start));
        insta::assert_yaml_snapshot!(metadata.attribute_type_ranges.first());
        insta::assert_yaml_snapshot!(metadata.attribute_type_ranges.last());

        metadata
            .attribute_data_ranges
            .sort_by(|a, b| a.start_offset.cmp(&b.start_offset));
        insta::assert_yaml_snapshot!(metadata.attribute_data_ranges.first());
        insta::assert_yaml_snapshot!(metadata.attribute_data_ranges.last());

        insta::assert_yaml_snapshot!(metadata.strings);
        insta::assert_yaml_snapshot!(metadata.string_literals);
    }
}
