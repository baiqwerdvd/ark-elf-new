use metadata_struct::{Il2CppCodeRegistration, Il2CppMetadataRegistration};
use versioned_serialization::{MetadataVersion, StructVersion, VersionedReadable};

use crate::Il2CppBinary;

impl Il2CppBinary {
    fn find_all_bytes(blob: &[u8], sig: &[u8], alignment: u32) -> Vec<u32> {
        if sig.is_empty() || blob.len() < sig.len() {
            return vec![];
        }
        let sig_len = sig.len() as u32;
        let mut bad = [0u32; 256];
        for b in bad.iter_mut() {
            *b = sig_len;
        }
        let last = sig_len - 1;
        for i in 0..last {
            bad[sig[i as usize] as usize] = last - i;
        }

        let mut result = vec![];
        let mut idx: u32 = 0;
        let blob_len = blob.len() as u32;
        while idx <= blob_len - sig_len {
            let mut i = last;
            while blob[(idx + i) as usize] == sig[i as usize] {
                if i == 0 {
                    result.push(idx);
                    break;
                }
                i -= 1;
            }
            idx += bad[blob[(idx + last) as usize] as usize];
            let misalign = idx % alignment;
            if misalign != 0 {
                idx += alignment - misalign;
            }
        }
        result
    }

    fn find_all_strings(blob: &[u8], s: &str) -> Vec<u32> {
        Self::find_all_bytes(blob, s.as_bytes(), 1)
    }

    fn find_all_dwords(blob: &[u8], word: u32) -> Vec<u32> {
        Self::find_all_bytes(blob, &word.to_le_bytes(), 4)
    }

    fn find_all_qwords(blob: &[u8], word: u64) -> Vec<u32> {
        Self::find_all_bytes(blob, &word.to_le_bytes(), 8)
    }

    fn find_all_words(&self, blob: &[u8], word: u64) -> Vec<u32> {
        match self.image.class {
            elf_reader::ElfClass::Elf32 => Self::find_all_dwords(blob, word as u32),
            elf_reader::ElfClass::Elf64 => Self::find_all_qwords(blob, word),
        }
    }

    fn find_all_mapped_words(&self, blob: &[u8], va: u64) -> Vec<u64> {
        let mut result = vec![];
        for off in self.find_all_words(blob, va) {
            if let Some(mapped) = self.image.map_offset_to_va(off as u64) {
                result.push(mapped);
            }
        }
        result
    }

    pub fn find_all_pointer_chains(&self, blob: &[u8], va: u64, indirections: usize) -> Vec<u64> {
        if indirections == 0 {
            return vec![va];
        }
        let mut result = Vec::new();
        for addr in self.find_all_mapped_words(blob, va) {
            if indirections == 1 {
                result.push(addr);
            } else {
                result.extend(self.find_all_pointer_chains(blob, addr, indirections - 1));
            }
        }
        result
    }

    pub fn image_scan(&mut self) -> (u64, u64) {
        // Read image bytes once (assumes you have image buffer available)
        let ptr_size: u64 = if self.image.class == elf_reader::ElfClass::Elf32 {
            4
        } else {
            8
        };

        let mut code_registration: u64 = 0;
        let mut metadata_registration: u64 = 0;

        // ---------- Find CodeRegistration ----------
        // Version gating: >= 24.2 uses string-based heuristics for mscorlib.dll
        if self.version >= MetadataVersion::V242 {
            // inner helper mirroring C# FindCodeRegistration()
            let mut find_code_registration = || -> u64 {
                let images_count = self.metadata.images.len();

                // Search for occurrences of the "mscorlib.dll\0" string
                for offset in Self::find_all_strings(&self.image.data_bytes, "mscorlib.dll\0") {
                    // Map file-offset -> VA
                    let va_opt = self.image.map_offset_to_va(offset as u64);
                    if va_opt.is_none() {
                        continue;
                    }
                    let va = va_opt.unwrap();

                    // Unwind from string pointer -> CodeGenModule -> CodeGenModules + x
                    let potential_code_gen_modules =
                        self.find_all_pointer_chains(&self.image.data_bytes, va, 2);
                    for potential_code_gen_modules_va in potential_code_gen_modules {
                        if self.metadata.version >= MetadataVersion::V270 {
                            // For >= 27: mscorlib.dll is always the last CodeGenModule
                            // try backtracking across images_count values
                            for i in (0..images_count).rev() {
                                let candidate_ptr_va = potential_code_gen_modules_va
                                    .wrapping_sub((i as u64) * ptr_size);
                                // find pointer chains that point to this candidate pointer
                                let potential_code_registration_ptrs = self
                                    .find_all_pointer_chains(
                                        &self.image.data_bytes,
                                        candidate_ptr_va,
                                        1,
                                    );
                                for potential_code_registration_ptr in
                                    potential_code_registration_ptrs
                                {
                                    // expected image count pointer sits just before code registration pointer
                                    let expected_image_count_ptr =
                                        potential_code_registration_ptr.saturating_sub(ptr_size);
                                    // read mapped word at expected_image_count_ptr
                                    let expected_image_count =
                                        self.image.read_mapped_word(expected_image_count_ptr);
                                    if expected_image_count as usize == images_count {
                                        return potential_code_registration_ptr;
                                    }
                                }
                            }
                        } else {
                            // < 27
                            for i in 0..images_count {
                                let candidate_ptr_va = potential_code_gen_modules_va
                                    .wrapping_sub((i as u64) * ptr_size);
                                let potential_code_registration_ptrs = self
                                    .find_all_pointer_chains(
                                        &self.image.data_bytes,
                                        candidate_ptr_va,
                                        1,
                                    );
                                if let Some(potential_code_registration_ptr) =
                                    potential_code_registration_ptrs.into_iter().next()
                                {
                                    // first match is acceptable for older versions
                                    return potential_code_registration_ptr;
                                }
                            }
                        }
                    }
                }

                0u64
            };

            let code_reg_va = find_code_registration();

            if code_reg_va == 0 {
                return (0, 0);
            }

            // The C# code then computes codeRegistration as (codeGenEndPtr - size_of(Il2CppCodeRegistration))
            // codeGenEndPtr = codeRegVa + ptrSize
            let code_gen_end_ptr = code_reg_va.wrapping_add(ptr_size);
            // compute size of Il2CppCodeRegistration for current metadata version and bitness
            let is_32 = self.image.class == elf_reader::ElfClass::Elf32;
            let cr_size = Il2CppCodeRegistration::size(&self.metadata.version, is_32);
            code_registration = code_gen_end_ptr.saturating_sub(cr_size as u64);

            // Read the struct to validate and possibly bump version (mirroring C# heuristics)
            if let Ok(mut cr) = self
                .image
                .read_mapped_versioned_object::<Il2CppCodeRegistration>(code_registration)
            {
                // C# heuristics: adjust versions for certain anomalies
                if self.metadata.version == MetadataVersion::V242 && cr.interop_data_count == 0 {
                    // bump to 24.3
                    // note: we don't mutate external metadata.version here; only recompute code_registration
                    let new_version = MetadataVersion::V243;
                    let cr_size_new = Il2CppCodeRegistration::size(&new_version, is_32);
                    code_registration = code_gen_end_ptr.saturating_sub(cr_size_new as u64);
                    // re-read if possible
                    let _ = self
                        .image
                        .read_mapped_versioned_object::<Il2CppCodeRegistration>(code_registration);
                }

                // other heuristics from C#:
                if self.metadata.version == MetadataVersion::V270
                    && cr.reverse_p_invoke_wrapper_count > 0x30000
                {
                    // bump to 27.1
                    let new_version = MetadataVersion::V271;
                    let cr_size_new = Il2CppCodeRegistration::size(&new_version, is_32);
                    code_registration = code_gen_end_ptr.saturating_sub(cr_size_new as u64);
                    if let Ok(cr2) = self
                        .image
                        .read_mapped_versioned_object::<Il2CppCodeRegistration>(code_registration)
                    {
                        cr = cr2; // update
                    }
                }

                if self.metadata.version == MetadataVersion::V244
                    && (cr.invoker_pointers_count > 0x50000
                        || cr.reverse_p_invoke_wrapper_count as u64
                            > cr.reverse_p_invoke_wrappers.pointer_value())
                {
                    // bump to 24.5
                    let new_version = MetadataVersion::V245;
                    let cr_size_new = Il2CppCodeRegistration::size(&new_version, is_32);
                    code_registration = code_gen_end_ptr.saturating_sub(cr_size_new as u64);
                    let _ = self
                        .image
                        .read_mapped_versioned_object::<Il2CppCodeRegistration>(code_registration);
                }

                if (self.metadata.version == MetadataVersion::V290
                    || self.metadata.version == MetadataVersion::V310)
                    && cr.generic_method_pointers_count as u64
                        >= cr.generic_method_pointers.pointer_value()
                {
                    // adjust Version to Tag2022 variant in C# code - here just adjust the size computation
                    let adjusted_version = StructVersion::new(
                        self.metadata.version.major,
                        self.metadata.version.minor,
                        Some(MetadataVersion::TAG_2022.to_string()),
                    );
                    let cr_size_new = Il2CppCodeRegistration::size(&adjusted_version, is_32);
                    code_registration = code_gen_end_ptr.saturating_sub(cr_size_new as u64);
                }
            } // if read struct succeeded
        } else {
            // <= 24.1 path: scan for the total number of method pointers first
            // The first item in CodeRegistration is the total number of method pointers
            let method_count = self
                .metadata
                .methods
                .iter()
                .filter(|m| (m.method_index as u32) != 0xffff_ffff)
                .count() as u64;
            let word_to_find = method_count;
            let vas = self.find_all_mapped_words(&self.image.data_bytes, word_to_find);
            for va in vas {
                // Read candidate CodeRegistration struct at VA
                if let Ok(cr) = self
                    .image
                    .read_mapped_versioned_object::<Il2CppCodeRegistration>(va)
                    && cr.custom_attribute_count as usize
                        == self.metadata.attribute_type_ranges.len()
                {
                    code_registration = va;
                    break;
                }
            }

            if code_registration == 0 {
                return (0, 0);
            }
        } // end CodeRegistration search

        // ---------- Find MetadataRegistration ----------
        // We use types length to find candidate MRs and then validate by checking metadata usages or
        // type definitions/field offsets counts per version like in C#.
        let mr_struct_size = Il2CppMetadataRegistration::size(
            &self.metadata.version,
            self.image.class == elf_reader::ElfClass::Elf32,
        ) as u64;
        let types_length = self.metadata.types.len() as u64;

        // candidate VAs are: find_all_mapped_words(types_length) and convert to candidate start addresses by subtracting mr_size and adding ptrSize*4
        let vas_for_types = self.find_all_mapped_words(&self.image.data_bytes, types_length);

        // each va in C# is transformed with `.Select(a => a - mrSize + ptrSize * 4);`
        let candidate_mr_vas: Vec<u64> = vas_for_types
            .into_iter()
            .map(|a| {
                a.saturating_sub(mr_struct_size)
                    .saturating_add(ptr_size * 4)
            })
            .collect();

        if self.metadata.version < MetadataVersion::V270 {
            for va in candidate_mr_vas {
                if let Ok(mr) = self
                    .image
                    .read_mapped_versioned_object::<Il2CppMetadataRegistration>(va)
                    && mr.metadata_usages_count as usize == self.metadata.metadata_usage_lists.len()
                {
                    metadata_registration = va;
                    break;
                }
            }
        } else {
            for va in candidate_mr_vas {
                if let Ok(mr) = self
                    .image
                    .read_mapped_versioned_object::<Il2CppMetadataRegistration>(va)
                    && (mr.type_definitions_sizes_count as usize == self.metadata.types.len())
                    && (mr.field_offsets_count as usize == self.metadata.types.len())
                {
                    metadata_registration = va;
                    break;
                }
            }
        }

        if metadata_registration == 0 {
            return (0, 0);
        }

        (code_registration, metadata_registration)
    }
}
