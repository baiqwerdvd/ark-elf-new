#![allow(unused_variables)]
#![allow(dead_code)]

use std::collections::HashMap;
use std::fmt::{self, Debug};
use std::fs::File;
use std::io::Cursor;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use bitflags::bitflags;
use byteorder::{BigEndian, LittleEndian, ReadBytesExt, WriteBytesExt};
use get_size2::GetSize;
use thiserror::Error;
use versioned_serialization::{BinaryReader, StructVersion, VersionedReadable};

#[derive(Debug, Error)]
pub enum ElfError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("invalid elf magic")]
    InvalidMagic,

    #[error("unsupported class")]
    UnsupportedClass,

    #[error("unsupported endianness")]
    UnsupportedEndian,

    #[error("invalid mapping")]
    InvalidMapping,

    #[error("parse error: {0}")]
    Parse(String),

    #[error("failed to map virtual address")]
    FailedToMapVirtualAddress,

    #[error("invalid address: {0}")]
    InvalidAddress(u64),

    #[error("binary reader error: {0}")]
    BinaryReaderError(#[from] versioned_serialization::BinaryReaderError),
}

/// ELF class
#[derive(Debug, Clone, Copy, PartialEq, Eq, GetSize)]
pub enum ElfClass {
    Elf32,
    Elf64,
}

/// Architecture machine
#[derive(Debug, Clone, Copy, PartialEq, Eq, GetSize)]
pub enum Machine {
    X86,
    X86_64,
    ARM,
    AARCH64,
    Unknown(u16),
}

impl fmt::Display for Machine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Machine::X86 => write!(f, "x86"),
            Machine::X86_64 => write!(f, "x64"),
            Machine::ARM => write!(f, "ARM"),
            Machine::AARCH64 => write!(f, "ARM64"),
            Machine::Unknown(x) => write!(f, "Unknown({})", x),
        }
    }
}

#[allow(unreachable_patterns)]
impl From<u16> for Machine {
    fn from(x: u16) -> Self {
        match x {
            3 => Machine::X86,
            0x3E => Machine::X86_64,
            40 | 0x28 => Machine::ARM,
            183 | 0xB7 => Machine::AARCH64,
            other => Machine::Unknown(other),
        }
    }
}

bitflags! {
    pub struct PhFlags: u32 {
        const PF_X = 1;
        const PF_W = 2;
        const PF_R = 4;
    }
}

// Program header types
pub const PT_LOAD: u32 = 1;
pub const PT_DYNAMIC: u32 = 2;
pub const PT_INTERP: u32 = 3;
pub const PT_NOTE: u32 = 4;

// Section types
pub const SHT_NULL: u32 = 0;
pub const SHT_PROGBITS: u32 = 1;
pub const SHT_SYMTAB: u32 = 2;
pub const SHT_STRTAB: u32 = 3;
pub const SHT_RELA: u32 = 4;
pub const SHT_HASH: u32 = 5;
pub const SHT_DYNAMIC: u32 = 6;
pub const SHT_REL: u32 = 9;

// DT tags
pub const DT_NULL: u64 = 0;
pub const DT_NEEDED: u64 = 1;
pub const DT_PLTRELSZ: u64 = 2;
pub const DT_PLTGOT: u64 = 3;
pub const DT_HASH: u64 = 4;
pub const DT_STRTAB: u64 = 5;
pub const DT_SYMTAB: u64 = 6;
pub const DT_RELA: u64 = 7;
pub const DT_RELASZ: u64 = 8;
pub const DT_RELAENT: u64 = 9;
pub const DT_STRSZ: u64 = 10;
pub const DT_REL: u64 = 17;
pub const DT_RELSZ: u64 = 18;
pub const DT_RELENT: u64 = 19;
pub const DT_PLTREL: u64 = 20;
pub const DT_JMPREL: u64 = 23;
pub const DT_INIT_ARRAY: u64 = 25;
pub const DT_INIT_ARRAYSZ: u64 = 27;

/// 常见 x86_64 relocation types
mod x86_64_reloc {
    pub const R_X86_64_NONE: u32 = 0;
    pub const R_X86_64_64: u32 = 1;
    pub const R_X86_64_PC32: u32 = 2;
    pub const R_X86_64_GOT32: u32 = 3;
    pub const R_X86_64_PLT32: u32 = 4;
    pub const R_X86_64_COPY: u32 = 5;
    pub const R_X86_64_GLOB_DAT: u32 = 6;
    pub const R_X86_64_JUMP_SLOT: u32 = 7;
    pub const R_X86_64_RELATIVE: u32 = 8;
    // ... more exist
}

/// 常见 aarch64 relocation types
mod aarch64_reloc {
    pub const R_AARCH64_NONE: u32 = 0;
    pub const R_AARCH64_ABS64: u32 = 257;
    pub const R_AARCH64_RELATIVE: u32 = 1027;
    pub const R_AARCH64_ADR_PREL_PG_HI21: u32 = 1030;
    // ... more exist
}

/// 常见 arm relocation types (ARM32)
mod arm_reloc {
    pub const R_ARM_NONE: u32 = 0;
    pub const R_ARM_ABS32: u32 = 2;
    pub const R_ARM_REL32: u32 = 3;
    pub const R_ARM_CALL: u32 = 28;
    pub const R_ARM_JUMP24: u32 = 29;
    // ... more exist
}

/// Relocation record (generic)
#[derive(Debug, Clone, GetSize)]
pub struct Reloc {
    pub offset: u64,         // virtual address
    pub sym_index: u64,      // symbol index (if any)
    pub rtype: u32,          // relocation type (architecture-specific)
    pub addend: Option<i64>, // for RELA entries; None for REL (we'll read from location)
}

/// Symbol entries
#[derive(Debug, Clone, GetSize)]
pub struct Sym32 {
    pub name_idx: u32,
    pub value: u32,
    pub size: u32,
    pub info: u8,
    pub other: u8,
    pub shndx: u16,
}

#[derive(Debug, Clone, GetSize)]
pub struct Sym64 {
    pub name_idx: u32,
    pub info: u8,
    pub other: u8,
    pub shndx: u16,
    pub value: u64,
    pub size: u64,
}

/// Program header 32/64
#[derive(Debug, Clone, GetSize)]
pub struct Phdr32 {
    pub p_type: u32,
    pub p_offset: u32,
    pub p_vaddr: u32,
    pub p_paddr: u32,
    pub p_filesz: u32,
    pub p_memsz: u32,
    pub p_flags: u32,
    pub p_align: u32,
}

#[derive(Debug, Clone, GetSize)]
pub struct Phdr64 {
    pub p_type: u32,
    pub p_flags: u32,
    pub p_offset: u64,
    pub p_vaddr: u64,
    pub p_paddr: u64,
    pub p_filesz: u64,
    pub p_memsz: u64,
    pub p_align: u64,
}

/// Section header (generic)
#[derive(Debug, Clone, GetSize)]
pub struct Shdr32 {
    pub name: u32,
    pub sh_type: u32,
    pub flags: u32,
    pub addr: u32,
    pub offset: u32,
    pub size: u32,
    pub link: u32,
    pub info: u32,
    pub addralign: u32,
    pub entsize: u32,
}

#[derive(Debug, Clone, GetSize)]
pub struct Shdr64 {
    pub name: u32,
    pub sh_type: u32,
    pub flags: u64,
    pub addr: u64,
    pub offset: u64,
    pub size: u64,
    pub link: u32,
    pub info: u32,
    pub addralign: u64,
    pub entsize: u64,
}

/// ELF reader core structure (generic over reader)
#[derive(Debug, Clone, GetSize)]
pub struct Elf {
    pub version: StructVersion,

    pub reader: BinaryReader, // internal cursor over image
    pub class: ElfClass,
    pub little_endian: bool,
    pub machine: Machine,
    // headers
    pub phdrs32: Vec<Phdr32>,
    pub phdrs64: Vec<Phdr64>,
    pub shdrs32: Vec<Shdr32>,
    pub shdrs64: Vec<Shdr64>,
    // dynamic parsing results
    pub dyn_entries: Vec<(u64, u64)>, // (d_tag, d_val)
    // symbol tables
    pub symtab32: Vec<Sym32>,
    pub symtab64: Vec<Sym64>,
    pub strtab: Vec<u8>,
    // relocations
    pub rels: Vec<Reloc>,
    // base file image (loaded into Vec<u8> for applying relocations)
    pub data_bytes: Vec<u8>,
    // file path used to load (optional)
    pub path: Option<String>,
    // optional: base virtual address for memory image (if loaded as memory image)
    pub base_va: Option<u64>,

    pub reverse_map_exclusions: Vec<(u32, u32)>,

    pub format: String,
    pub is_32bit: bool,
}

impl Elf {
    /// Create from reader and read into memory image (pull whole file into Vec<u8>)
    pub fn from_reader(mut reader: Cursor<Vec<u8>>) -> Result<Self, ElfError> {
        // read first 16 bytes to identify
        let mut ident = [0u8; 16];
        reader.seek(SeekFrom::Start(0))?;
        reader.read_exact(&mut ident)?;
        if ident[0] != 0x7f || &ident[1..4] != b"ELF" {
            return Err(ElfError::InvalidMagic);
        }
        let class = match ident[4] {
            1 => ElfClass::Elf32,
            2 => ElfClass::Elf64,
            _ => return Err(ElfError::UnsupportedClass),
        };
        let is_32bit = match class {
            ElfClass::Elf32 => true,
            ElfClass::Elf64 => false,
        };

        let le = match ident[5] {
            1 => true,
            2 => false,
            _ => return Err(ElfError::UnsupportedEndian),
        };

        // read whole file into Vec<u8> (so we can modify)
        reader.seek(SeekFrom::Start(0))?;
        let mut image = Vec::new();
        reader.read_to_end(&mut image)?;
        // create cursor for parsing
        let cur = BinaryReader::new(image.clone().into(), le, is_32bit);

        // parse headers
        let mut elf = Elf {
            version: StructVersion::default(),
            reader: cur,
            class,
            little_endian: le,
            machine: Machine::Unknown(0),
            phdrs32: Vec::new(),
            phdrs64: Vec::new(),
            shdrs32: Vec::new(),
            shdrs64: Vec::new(),
            dyn_entries: Vec::new(),
            symtab32: Vec::new(),
            symtab64: Vec::new(),
            strtab: Vec::new(),
            rels: Vec::new(),
            data_bytes: image,
            path: None,
            base_va: None,

            reverse_map_exclusions: Vec::new(),

            format: if is_32bit {
                "ELF32".into()
            } else {
                "ELF64".into()
            },
            is_32bit,
        };

        // parse ELF header fully and phdr/shdr
        elf.parse_elf_header_and_tables()?;

        Ok(elf)
    }

    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, ElfError> {
        let p = path.as_ref().to_string_lossy().to_string();
        let mut f = File::open(&path)?;
        let mut d = Vec::new();
        f.read_to_end(&mut d)?;
        let r = Cursor::new(d);
        let mut elf = Elf::from_reader(r)?;
        elf.path = Some(p);
        Ok(elf)
    }

    pub fn set_version(&mut self, version: &StructVersion) {
        self.version = version.clone();
        self.reader.set_metadata_version(version);
    }

    /// internal helpers to read depending on endianness
    fn read_u16_at(&self, cursor: &mut Cursor<&Vec<u8>>, off: u64) -> Result<u16, ElfError> {
        cursor.set_position(off);
        if self.little_endian {
            Ok(cursor.read_u16::<LittleEndian>()?)
        } else {
            Ok(cursor.read_u16::<BigEndian>()?)
        }
    }
    fn read_u32_at(&self, cursor: &mut Cursor<&Vec<u8>>, off: u64) -> Result<u32, ElfError> {
        cursor.set_position(off);
        if self.little_endian {
            Ok(cursor.read_u32::<LittleEndian>()?)
        } else {
            Ok(cursor.read_u32::<BigEndian>()?)
        }
    }
    fn read_u64_at(&self, cursor: &mut Cursor<&Vec<u8>>, off: u64) -> Result<u64, ElfError> {
        cursor.set_position(off);
        if self.little_endian {
            Ok(cursor.read_u64::<LittleEndian>()?)
        } else {
            Ok(cursor.read_u64::<BigEndian>()?)
        }
    }

    /// parse ELF header (e_ident already peeked previously) and populate PHDR / SHDR arrays
    fn parse_elf_header_and_tables(&mut self) -> Result<(), ElfError> {
        let cursor = &mut Cursor::new(&self.data_bytes);
        cursor.set_position(0);
        // read 16 bytes ident
        let mut ident = [0u8; 16];
        cursor.read_exact(&mut ident).map_err(ElfError::Io)?;
        // after ident, header fields differ
        match self.class {
            ElfClass::Elf32 => {
                // offsets from start (after ident)
                let e_type = self.read_u16_at(cursor, 16)?;
                let e_machine = self.read_u16_at(cursor, 18)?;
                self.machine = Machine::from(e_machine);
                let e_version = self.read_u32_at(cursor, 20)?;
                let e_entry = self.read_u32_at(cursor, 24)? as u64;
                let e_phoff = self.read_u32_at(cursor, 28)? as u64;
                let e_shoff = self.read_u32_at(cursor, 32)? as u64;
                let e_flags = self.read_u32_at(cursor, 36)?;
                let e_ehsize = self.read_u16_at(cursor, 40)?;
                let e_phentsize = self.read_u16_at(cursor, 42)?;
                let e_phnum = self.read_u16_at(cursor, 44)?;
                let e_shentsize = self.read_u16_at(cursor, 46)?;
                let e_shnum = self.read_u16_at(cursor, 48)?;
                let e_shstrndx = self.read_u16_at(cursor, 50)?;
                // parse program headers
                for i in 0..(e_phnum as u64) {
                    let off = e_phoff + i * (e_phentsize as u64);
                    let p_type = self.read_u32_at(cursor, off)?;
                    let p_offset = self.read_u32_at(cursor, off + 4)?;
                    let p_vaddr = self.read_u32_at(cursor, off + 8)?;
                    let p_paddr = self.read_u32_at(cursor, off + 12)?;
                    let p_filesz = self.read_u32_at(cursor, off + 16)?;
                    let p_memsz = self.read_u32_at(cursor, off + 20)?;
                    let p_flags = self.read_u32_at(cursor, off + 24)?;
                    let p_align = self.read_u32_at(cursor, off + 28)?;
                    self.phdrs32.push(Phdr32 {
                        p_type,
                        p_offset,
                        p_vaddr,
                        p_paddr,
                        p_filesz,
                        p_memsz,
                        p_flags,
                        p_align,
                    });
                }
                // parse section headers
                for i in 0..(e_shnum as u64) {
                    let off = e_shoff + i * (e_shentsize as u64);
                    let name = self.read_u32_at(cursor, off)?;
                    let sh_type = self.read_u32_at(cursor, off + 4)?;
                    let flags = self.read_u32_at(cursor, off + 8)?;
                    let addr = self.read_u32_at(cursor, off + 12)?;
                    let offset = self.read_u32_at(cursor, off + 16)?;
                    let size = self.read_u32_at(cursor, off + 20)?;
                    let link = self.read_u32_at(cursor, off + 24)?;
                    let info = self.read_u32_at(cursor, off + 28)?;
                    let addralign = self.read_u32_at(cursor, off + 32)?;
                    let entsize = self.read_u32_at(cursor, off + 36)?;
                    self.shdrs32.push(Shdr32 {
                        name,
                        sh_type,
                        flags,
                        addr,
                        offset,
                        size,
                        link,
                        info,
                        addralign,
                        entsize,
                    });
                }
                // parse dynamic if present (via PT_DYNAMIC)
                // collect DT entries from p_vaddr/p_offset
                for ph in &self.phdrs32 {
                    if ph.p_type == PT_DYNAMIC {
                        // dynamic entries are 8 bytes each (d_tag,d_val)
                        let mut off = ph.p_offset as u64;
                        loop {
                            if off + 8 > self.data_bytes.len() as u64 {
                                break;
                            }
                            let d_tag = self.read_u32_at(cursor, off)? as u64;
                            let d_val = self.read_u32_at(cursor, off + 4)? as u64;
                            self.dyn_entries.push((d_tag, d_val));
                            off += 8;
                            if d_tag == DT_NULL {
                                break;
                            }
                        }
                    }
                }
                // parse any .dynsym/.dynstr or .rel/.rela sections if present
                // find .dynstr by section type STRTAB and name index via shstrtab later if needed
                // We'll parse symtab/strtab after building section name string table
                // Build shstrtab to get section names (if present)
                if (e_shstrndx as usize) < self.shdrs32.len() && e_shstrndx != 0 {
                    let shstr = &self.shdrs32[e_shstrndx as usize];
                    let offset = shstr.offset as usize;
                    let size = shstr.size as usize;
                    if offset + size <= self.data_bytes.len() {
                        let shstrtab = &self.data_bytes[offset..offset + size];
                        // helper to get name from name index
                        let mut section_name_map: HashMap<usize, String> = HashMap::new();
                        for (i, sh) in self.shdrs32.iter().enumerate() {
                            let idx = sh.name as usize;
                            if idx != 0 && idx < shstrtab.len() {
                                // read cstring at idx
                                let mut end = idx;
                                while end < shstrtab.len() && shstrtab[end] != 0 {
                                    end += 1;
                                }
                                let name = String::from_utf8_lossy(&shstrtab[idx..end]).to_string();
                                section_name_map.insert(i, name);
                            } else {
                                section_name_map.insert(i, String::new());
                            }
                        }
                        // Scan shdrs for symtab/strtab/rel/rela sections by name
                        for (i, sh) in self.shdrs32.iter().enumerate() {
                            let nm = section_name_map.get(&i).map(|s| s.as_str()).unwrap_or("");
                            if nm == ".dynsym" || nm == ".symtab" {
                                // parse symtab later (we need linked strtab)
                            }
                            if nm == ".dynstr" || nm == ".strtab" {
                                // store strtab bytes
                            }
                            // parse rel/rela sections
                            if sh.sh_type == SHT_RELA || sh.sh_type == SHT_REL {
                                // read entries
                                // we'll parse general relocations in a subsequent pass
                            }
                        }
                    }
                }
            }
            ElfClass::Elf64 => {
                let e_type = self.read_u16_at(cursor, 16)?;
                let e_machine = self.read_u16_at(cursor, 18)?;
                self.machine = Machine::from(e_machine);
                let e_version = self.read_u32_at(cursor, 20)?;
                let e_entry = self.read_u64_at(cursor, 24)?;
                let e_phoff = self.read_u64_at(cursor, 32)?;
                let e_shoff = self.read_u64_at(cursor, 40)?;
                let e_flags = self.read_u32_at(cursor, 48)?;
                let e_ehsize = self.read_u16_at(cursor, 52)?;
                let e_phentsize = self.read_u16_at(cursor, 54)?;
                let e_phnum = self.read_u16_at(cursor, 56)?;
                let e_shentsize = self.read_u16_at(cursor, 58)?;
                let e_shnum = self.read_u16_at(cursor, 60)?;
                let e_shstrndx = self.read_u16_at(cursor, 62)?;
                // phdrs
                for i in 0..(e_phnum as u64) {
                    let off = e_phoff + i * (e_phentsize as u64);
                    let p_type = self.read_u32_at(cursor, off)?;
                    let p_flags = self.read_u32_at(cursor, off + 4)?;
                    let p_offset = self.read_u64_at(cursor, off + 8)?;
                    let p_vaddr = self.read_u64_at(cursor, off + 16)?;
                    let p_paddr = self.read_u64_at(cursor, off + 24)?;
                    let p_filesz = self.read_u64_at(cursor, off + 32)?;
                    let p_memsz = self.read_u64_at(cursor, off + 40)?;
                    let p_align = self.read_u64_at(cursor, off + 48)?;
                    self.phdrs64.push(Phdr64 {
                        p_type,
                        p_flags,
                        p_offset,
                        p_vaddr,
                        p_paddr,
                        p_filesz,
                        p_memsz,
                        p_align,
                    });
                }
                // shdrs
                for i in 0..(e_shnum as u64) {
                    let off = e_shoff + i * (e_shentsize as u64);
                    let name = self.read_u32_at(cursor, off)?;
                    let sh_type = self.read_u32_at(cursor, off + 4)?;
                    let flags = self.read_u64_at(cursor, off + 8)?;
                    let addr = self.read_u64_at(cursor, off + 16)?;
                    let offset = self.read_u64_at(cursor, off + 24)?;
                    let size = self.read_u64_at(cursor, off + 32)?;
                    let link = self.read_u32_at(cursor, off + 40)?;
                    let info = self.read_u32_at(cursor, off + 44)?;
                    let addralign = self.read_u64_at(cursor, off + 48)?;
                    let entsize = self.read_u64_at(cursor, off + 56)?;
                    self.shdrs64.push(Shdr64 {
                        name,
                        sh_type,
                        flags,
                        addr,
                        offset,
                        size,
                        link,
                        info,
                        addralign,
                        entsize,
                    });
                }
                // parse dynamic via PT_DYNAMIC
                for ph in &self.phdrs64 {
                    if ph.p_type == PT_DYNAMIC {
                        let mut off = ph.p_offset;
                        loop {
                            if off + 16 > self.data_bytes.len() as u64 {
                                break;
                            }
                            let d_tag = self.read_u64_at(cursor, off)?;
                            let d_val = self.read_u64_at(cursor, off + 8)?;
                            self.dyn_entries.push((d_tag, d_val));
                            off += 16;
                            if d_tag == DT_NULL {
                                break;
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Helper: map a virtual address to a file offset using PT_LOAD
    /// Returns None if no mapping found.
    pub fn map_va_to_offset(&self, va: u64) -> Option<u64> {
        match self.class {
            ElfClass::Elf32 => {
                let va32 = (va & 0xffff_ffff) as u32;
                for ph in &self.phdrs32 {
                    if ph.p_type != PT_LOAD {
                        continue;
                    }
                    let start = ph.p_vaddr;
                    let end = ph.p_vaddr.wrapping_add(ph.p_filesz);
                    if va32 >= start && va32 < end {
                        let delta = va32 - ph.p_vaddr;
                        return Some(ph.p_offset as u64 + delta as u64);
                    }
                }
                None
            }
            ElfClass::Elf64 => {
                for ph in &self.phdrs64 {
                    if ph.p_type != PT_LOAD {
                        continue;
                    }
                    let start = ph.p_vaddr;
                    let end = ph.p_vaddr.wrapping_add(ph.p_filesz);
                    if va >= start && va < end {
                        let delta = va - ph.p_vaddr;
                        return Some(ph.p_offset + delta);
                    }
                }
                None
            }
        }
    }

    /// Parse dynamic entries & populate symtab/strtab and reloc lists.
    /// Call after parse_elf_header_and_tables.
    pub fn parse_dynamic_and_symtab(&mut self) -> Result<(), ElfError> {
        // First glean addresses/offsets from dyn_entries
        let mut dt_symtab: Option<u64> = None;
        let mut dt_strtab: Option<u64> = None;
        let mut dt_strsz: Option<u64> = None;
        let mut dt_rela: Option<u64> = None;
        let mut dt_relasz: Option<u64> = None;
        let mut dt_relaent: Option<u64> = None;
        let mut dt_rel: Option<u64> = None;
        let mut dt_relsz: Option<u64> = None;
        let mut dt_relent: Option<u64> = None;
        let mut _dt_jmprel: Option<u64> = None;
        let mut _dt_pltrelsz: Option<u64> = None;

        for &(tag, val) in &self.dyn_entries {
            match tag {
                DT_SYMTAB => {
                    dt_symtab = Some(val);
                }
                DT_STRTAB => {
                    dt_strtab = Some(val);
                }
                DT_STRSZ => {
                    dt_strsz = Some(val);
                }
                DT_RELA => {
                    dt_rela = Some(val);
                }
                DT_RELASZ => {
                    dt_relasz = Some(val);
                }
                DT_RELAENT => {
                    dt_relaent = Some(val);
                }
                DT_REL => {
                    dt_rel = Some(val);
                }
                DT_RELSZ => {
                    dt_relsz = Some(val);
                }
                DT_RELENT => {
                    dt_relent = Some(val);
                }
                DT_JMPREL => {
                    _dt_jmprel = Some(val);
                }
                DT_PLTRELSZ => {
                    _dt_pltrelsz = Some(val);
                }
                _ => {}
            }
        }

        // Resolve addresses to file offsets
        let cursor = &mut Cursor::new(&self.data_bytes);

        // strtab
        if let Some(strtab_va) = dt_strtab {
            if let Some(off) = self.map_va_to_offset(strtab_va) {
                let off_us = off as usize;
                if let Some(sz) = dt_strsz {
                    let end = off_us + (sz as usize);
                    if end <= self.data_bytes.len() {
                        self.strtab = self.data_bytes[off_us..end].to_vec();
                    } else {
                        // maybe truncated; read until first NUL?
                        self.strtab = self.data_bytes[off_us..].to_vec();
                    }
                } else {
                    // guess: until next section? just take rest
                    self.strtab = self.data_bytes[off_us..].to_vec();
                }
            } else {
                tracing::warn!("DT_STRTAB VA {:x} can't map to file offset", strtab_va);
            }
        }

        // symtab: parse sym entries if we know symtab addr and have strtab
        if let Some(symtab_va) = dt_symtab {
            if let Some(sym_off) = self.map_va_to_offset(symtab_va) {
                // But we don't know sym entry size here; check class
                match self.class {
                    ElfClass::Elf32 => {
                        // parse syms until next table? hard to know; but DT_STRTAB or DT_HASH can help.
                        // We'll parse until we hit an invalid name index or end of image.
                        let mut off = sym_off;
                        while (off as usize + 16) <= self.data_bytes.len() {
                            // Elf32 sym size = 16
                            let name = self.read_u32_at(cursor, off)?;
                            let value = self.read_u32_at(cursor, off + 4)?;
                            let size = self.read_u32_at(cursor, off + 8)?;
                            let info = {
                                cursor.set_position(off + 12);
                                cursor.read_u8().map_err(ElfError::Io)?
                            };
                            let other = {
                                cursor.set_position(off + 13);
                                cursor.read_u8().map_err(ElfError::Io)?
                            };
                            let shndx = self.read_u16_at(cursor, off + 14)?;
                            // Some heuristics: break if name is zero and value is zero and size zero & shndx zero repeatedly
                            let sym = Sym32 {
                                name_idx: name,
                                value,
                                size,
                                info,
                                other,
                                shndx,
                            };
                            self.symtab32.push(sym);
                            off += 16;
                            // stop if too many
                            if self.symtab32.len() > 1_000_000 {
                                break;
                            }
                        }
                    }
                    ElfClass::Elf64 => {
                        let mut off = sym_off;
                        while (off as usize + 24) <= self.data_bytes.len() {
                            // Elf64 sym size = 24
                            let name = self.read_u32_at(cursor, off)?; // st_name
                            let info = {
                                cursor.set_position(off + 4);
                                cursor.read_u8().map_err(ElfError::Io)?
                            };
                            let other = {
                                cursor.set_position(off + 5);
                                cursor.read_u8().map_err(ElfError::Io)?
                            };
                            let shndx = self.read_u16_at(cursor, off + 6)?;
                            let value = self.read_u64_at(cursor, off + 8)?;
                            let size = self.read_u64_at(cursor, off + 16)?;
                            let sym = Sym64 {
                                name_idx: name,
                                info,
                                other,
                                shndx,
                                value,
                                size,
                            };
                            self.symtab64.push(sym);
                            off += 24;
                            if self.symtab64.len() > 1_000_000 {
                                break;
                            }
                        }
                    }
                }
            } else {
                tracing::warn!("DT_SYMTAB VA {:x} can't map to file offset", symtab_va);
            }
        }

        // parse RELA entries if present
        if let Some(rela_va) = dt_rela {
            let entsize =
                dt_relaent.unwrap_or((if self.class == ElfClass::Elf32 { 8 } else { 24 }) as u64);
            let total = dt_relasz.unwrap_or(0);
            if total > 0 {
                let entries = total / entsize;
                let mut cur_va = rela_va;
                for _ in 0..entries {
                    // read entry from VA -> file offset -> parse
                    if let Some(off) = self.map_va_to_offset(cur_va) {
                        match self.class {
                            ElfClass::Elf32 => {
                                // Elf32 Rela: r_offset (4), r_info (4), r_addend (4) => but note: rela for 32-bit sometimes not used
                                let r_offset = self.read_u32_at(cursor, off)? as u64;
                                let r_info = self.read_u32_at(cursor, off + 4)? as u64;
                                let r_addend = self.read_u32_at(cursor, off + 8)? as i64;
                                let sym = r_info >> 8;
                                let rtype = (r_info & 0xff) as u32;
                                self.rels.push(Reloc {
                                    offset: r_offset,
                                    sym_index: sym,
                                    rtype,
                                    addend: Some(r_addend),
                                });
                            }
                            ElfClass::Elf64 => {
                                // r_offset (8), r_info (8), r_addend (8)
                                let r_offset = self.read_u64_at(cursor, off)?;
                                let r_info = self.read_u64_at(cursor, off + 8)?;
                                let r_addend = self.read_u64_at(cursor, off + 16)? as i64;
                                let sym = r_info >> 32;
                                let rtype = (r_info & 0xffffffff) as u32;

                                let dt_start = self
                                    .map_va_to_offset(rela_va)
                                    .ok_or(ElfError::InvalidMapping)?
                                    as u32;
                                let dt_end = dt_start + (entries * entsize) as u32 - 1;
                                self.reverse_map_exclusions.push((dt_start, dt_end));
                                // reverseMapExclusions.Add((dt_start, (uint) (dt_start + dt_rel_count * dt_item_size - 1)));
                                self.rels.push(Reloc {
                                    offset: r_offset,
                                    sym_index: sym,
                                    rtype,
                                    addend: Some(r_addend),
                                });
                            }
                        }
                    }
                    cur_va += entsize;
                }
            }
        }

        // parse REL entries (no addend)
        if let Some(rel_va) = dt_rel {
            let entsize =
                dt_relent.unwrap_or((if self.class == ElfClass::Elf32 { 8 } else { 16 }) as u64);
            let total = dt_relsz.unwrap_or(0);
            if total > 0 {
                let entries = total / entsize;
                let mut cur_va = rel_va;
                for _ in 0..entries {
                    if let Some(off) = self.map_va_to_offset(cur_va) {
                        match self.class {
                            ElfClass::Elf32 => {
                                let r_offset = self.read_u32_at(cursor, off)? as u64;
                                let r_info = self.read_u32_at(cursor, off + 4)? as u64;
                                let sym = r_info >> 8;
                                let rtype = (r_info & 0xff) as u32;
                                self.rels.push(Reloc {
                                    offset: r_offset,
                                    sym_index: sym,
                                    rtype,
                                    addend: None,
                                });
                            }
                            ElfClass::Elf64 => {
                                let r_offset = self.read_u64_at(cursor, off)?;
                                let r_info = self.read_u64_at(cursor, off + 8)?;
                                let sym = r_info >> 32;
                                let rtype = (r_info & 0xffffffff) as u32;

                                let dt_start = self
                                    .map_va_to_offset(rel_va)
                                    .ok_or(ElfError::InvalidMapping)?
                                    as u32;
                                let dt_end = dt_start + (entries * entsize) as u32 - 1;
                                self.reverse_map_exclusions.push((dt_start, dt_end));
                                self.rels.push(Reloc {
                                    offset: r_offset,
                                    sym_index: sym,
                                    rtype,
                                    addend: None,
                                });
                            }
                        }
                    }
                    cur_va += entsize;
                }
            }
        }

        // Also consider DT_JMPREL / DT_PLTREL (PLT relocations)
        if let Some(jmp_va) = self
            .dyn_entries
            .iter()
            .find(|&&(t, _)| t == DT_JMPREL)
            .map(|&(_, v)| v)
        {
            let pltrel = self
                .dyn_entries
                .iter()
                .find(|&&(t, _)| t == DT_PLTREL)
                .map(|&(_, v)| v);
            let pltrel_type = pltrel.unwrap_or(0);
            // length from DT_PLTRELSZ
            let plt_sz = self
                .dyn_entries
                .iter()
                .find(|&&(t, _)| t == DT_PLTRELSZ)
                .map(|&(_, v)| v)
                .unwrap_or(0);
            if plt_sz > 0 {
                // choose entry size by class / type
                let entsize = if self.class == ElfClass::Elf32 { 8 } else { 24 };
                let mut cur_va = jmp_va;
                let entries = plt_sz / (entsize as u64);
                for _ in 0..entries {
                    if let Some(off) = self.map_va_to_offset(cur_va) {
                        if self.class == ElfClass::Elf32 {
                            let r_offset = self.read_u32_at(cursor, off)? as u64;
                            let r_info = self.read_u32_at(cursor, off + 4)? as u64;
                            let sym = r_info >> 8;
                            let rtype = (r_info & 0xff) as u32;
                            self.rels.push(Reloc {
                                offset: r_offset,
                                sym_index: sym,
                                rtype,
                                addend: None,
                            });
                        } else {
                            let r_offset = self.read_u64_at(cursor, off)?;
                            let r_info = self.read_u64_at(cursor, off + 8)?;
                            let sym = r_info >> 32;
                            let rtype = (r_info & 0xffffffff) as u32;
                            self.rels.push(Reloc {
                                offset: r_offset,
                                sym_index: sym,
                                rtype,
                                addend: None,
                            });
                        }
                    }
                    cur_va += entsize as u64;
                }
            }
        }

        Ok(())
    }

    /// Apply relocations to internal image buffer.
    ///
    /// `base_address` is used for RELATIVE relocations when the binary is loaded at a different base.
    /// If None, base_address defaults to 0 (i.e., no rebasing)
    pub fn apply_relocations_to_image(
        &mut self,
        base_address: Option<u64>,
    ) -> Result<(), ElfError> {
        let base = base_address.unwrap_or(self.base_va.unwrap_or(0));
        let cursor = &mut Cursor::new(&mut self.data_bytes);

        for rel in &self.rels {
            // compute file offset for relocation location
            let loc_va = rel.offset;
            let loc_off_opt = self.map_va_to_offset(loc_va);
            if loc_off_opt.is_none() {
                tracing::warn!("reloc: can't map VA {:x} -> file offset, skipping", loc_va);
                continue;
            }
            let loc_off = loc_off_opt.unwrap();

            // For REL type (addend None), fetch existing value as default addend
            let addend: i64 = match rel.addend {
                Some(a) => a,
                None => {
                    // Determine size to read depending on arch/type
                    // For x86_64 ABS64 / RELATIVE etc: 8 bytes
                    // For 32-bit: 4 bytes

                    if self.class == ElfClass::Elf64 {
                        let v = self.read_u64_at(&mut Cursor::new(&self.data_bytes), loc_off)?;
                        v as i64
                    } else {
                        let v = self.read_u32_at(&mut Cursor::new(&self.data_bytes), loc_off)?;
                        v as i64
                    }
                }
            };

            // Symbol value resolution: if sym_index != 0, try to get symbol value
            let sym_val: Option<u64> = if rel.sym_index != 0 {
                match self.class {
                    ElfClass::Elf32 => {
                        if (rel.sym_index as usize) < self.symtab32.len() {
                            Some(self.symtab32[rel.sym_index as usize].value as u64)
                        } else {
                            None
                        }
                    }
                    ElfClass::Elf64 => {
                        if (rel.sym_index as usize) < self.symtab64.len() {
                            Some(self.symtab64[rel.sym_index as usize].value)
                        } else {
                            None
                        }
                    }
                }
            } else {
                None
            };

            // Apply by architecture & relocation type
            match self.machine {
                Machine::X86_64 => {
                    match rel.rtype {
                        x86_64_reloc::R_X86_64_RELATIVE => {
                            // write (base + addend) into location (8 bytes)
                            let val = base.wrapping_add(addend as u64);
                            // write to file offset (little-endian)
                            let off = loc_off as usize;
                            if off + 8 <= self.data_bytes.len() {
                                let mut cur = Cursor::new(&mut self.data_bytes[off..off + 8]);
                                if self.little_endian {
                                    cur.write_u64::<LittleEndian>(val).map_err(ElfError::Io)?;
                                } else {
                                    cur.write_u64::<BigEndian>(val).map_err(ElfError::Io)?;
                                }
                            } else {
                                tracing::warn!("write out of bounds RELATIVE at off {:x}", off);
                            }
                        }
                        x86_64_reloc::R_X86_64_64 => {
                            // S + A
                            let s = sym_val.unwrap_or(0);
                            let val = s.wrapping_add(addend as u64);
                            let off = loc_off as usize;
                            if off + 8 <= self.data_bytes.len() {
                                let mut cur = Cursor::new(&mut self.data_bytes[off..off + 8]);
                                if self.little_endian {
                                    cur.write_u64::<LittleEndian>(val).map_err(ElfError::Io)?;
                                } else {
                                    cur.write_u64::<BigEndian>(val).map_err(ElfError::Io)?;
                                }
                            } else {
                                tracing::warn!("write out of bounds R_X86_64_64 at off {:x}", off);
                            }
                        }
                        x86_64_reloc::R_X86_64_PC32 => {
                            // S + A - P (32-bit)
                            let s = sym_val.unwrap_or(0);
                            let p = loc_va;
                            let val = (s as i128 + addend as i128 - p as i128) as i32;
                            let off = loc_off as usize;
                            if off + 4 <= self.data_bytes.len() {
                                let mut cur = Cursor::new(&mut self.data_bytes[off..off + 4]);
                                if self.little_endian {
                                    cur.write_i32::<LittleEndian>(val).map_err(ElfError::Io)?;
                                } else {
                                    cur.write_i32::<BigEndian>(val).map_err(ElfError::Io)?;
                                }
                            } else {
                                tracing::warn!(
                                    "write out of bounds R_X86_64_PC32 at off {:x}",
                                    off
                                );
                            }
                        }
                        x86_64_reloc::R_X86_64_GLOB_DAT
                        | x86_64_reloc::R_X86_64_JUMP_SLOT
                        | x86_64_reloc::R_X86_64_COPY => {
                            // write S (or S + A) to location (8 bytes) — for dynamic linking we would resolve symbol at runtime.
                            let s = sym_val.unwrap_or(0);
                            let val = s.wrapping_add(addend as u64);
                            let off = loc_off as usize;
                            if off + 8 <= self.data_bytes.len() {
                                let mut cur = Cursor::new(&mut self.data_bytes[off..off + 8]);
                                if self.little_endian {
                                    cur.write_u64::<LittleEndian>(val).map_err(ElfError::Io)?;
                                } else {
                                    cur.write_u64::<BigEndian>(val).map_err(ElfError::Io)?;
                                }
                            } else {
                                tracing::warn!("write out of bounds GLOB_DAT at off {:x}", off);
                            }
                        }
                        other => {
                            tracing::trace!(
                                "x86_64 reloc type {} at {:x} not fully implemented, skipping",
                                other,
                                loc_va
                            );
                        }
                    }
                }
                Machine::AARCH64 => {
                    match rel.rtype {
                        aarch64_reloc::R_AARCH64_RELATIVE => {
                            // write base + addend (64-bit)
                            let val = base.wrapping_add(addend as u64);
                            let off = loc_off as usize;
                            if off + 8 <= self.data_bytes.len() {
                                let mut cur = Cursor::new(&mut self.data_bytes[off..off + 8]);
                                if self.little_endian {
                                    cur.write_u64::<LittleEndian>(val).map_err(ElfError::Io)?;
                                } else {
                                    cur.write_u64::<BigEndian>(val).map_err(ElfError::Io)?;
                                }
                            } else {
                                tracing::warn!(
                                    "write out of bounds AARCH64_RELATIVE at off {:x}",
                                    off
                                );
                            }
                        }
                        aarch64_reloc::R_AARCH64_ABS64 => {
                            let s = sym_val.unwrap_or(0);
                            let val = s.wrapping_add(addend as u64);
                            let off = loc_off as usize;
                            if off + 8 <= self.data_bytes.len() {
                                let mut cur = Cursor::new(&mut self.data_bytes[off..off + 8]);
                                if self.little_endian {
                                    cur.write_u64::<LittleEndian>(val).map_err(ElfError::Io)?;
                                } else {
                                    cur.write_u64::<BigEndian>(val).map_err(ElfError::Io)?;
                                }
                            } else {
                                tracing::warn!(
                                    "write out of bounds AARCH64_ABS64 at off {:x}",
                                    off
                                );
                            }
                        }
                        other => {
                            tracing::trace!(
                                "aarch64 reloc type {} at {:x} not handled",
                                other,
                                loc_va
                            );
                        }
                    }
                }
                Machine::ARM => match rel.rtype {
                    arm_reloc::R_ARM_ABS32 => {
                        let s = sym_val.unwrap_or(0);
                        let val = s.wrapping_add(addend as u64) as u32;
                        let off = loc_off as usize;
                        if off + 4 <= self.data_bytes.len() {
                            let mut cur = Cursor::new(&mut self.data_bytes[off..off + 4]);
                            if self.little_endian {
                                cur.write_u32::<LittleEndian>(val).map_err(ElfError::Io)?;
                            } else {
                                cur.write_u32::<BigEndian>(val).map_err(ElfError::Io)?;
                            }
                        } else {
                            tracing::warn!("write out of bounds ARM_ABS32 at off {:x}", off);
                        }
                    }
                    arm_reloc::R_ARM_REL32 => {
                        let s = sym_val.unwrap_or(0);
                        let p = loc_va;
                        let val = (s as i128 + addend as i128 - p as i128) as i32;
                        let off = loc_off as usize;
                        if off + 4 <= self.data_bytes.len() {
                            let mut cur = Cursor::new(&mut self.data_bytes[off..off + 4]);
                            if self.little_endian {
                                cur.write_i32::<LittleEndian>(val).map_err(ElfError::Io)?;
                            } else {
                                cur.write_i32::<BigEndian>(val).map_err(ElfError::Io)?;
                            }
                        } else {
                            tracing::warn!("write out of bounds ARM_REL32 at off {:x}", off);
                        }
                    }
                    other => {
                        tracing::trace!("arm reloc type {} at {:x} not handled", other, loc_va);
                    }
                },
                Machine::X86 => {
                    // 32-bit x86
                    match rel.rtype {
                        1 /*R_386_32*/ => {
                            let s = sym_val.unwrap_or(0);
                            let val = (s.wrapping_add(addend as u64) & 0xffff_ffff) as u32;
                            let off = loc_off as usize;
                            if off+4 <= self.data_bytes.len() {
                                let mut cur = Cursor::new(&mut self.data_bytes[off..off+4]);
                                if self.little_endian {
                                    cur.write_u32::<LittleEndian>(val).map_err(ElfError::Io)?;
                                } else {
                                    cur.write_u32::<BigEndian>(val).map_err(ElfError::Io)?;
                                }
                            } else {
                                tracing::warn!("write out of bounds x86 R_386_32 at off {:x}", off);
                            }
                        }
                        2 /*R_386_PC32*/ => {
                            let s = sym_val.unwrap_or(0);
                            let p = loc_va;
                            let val = (s as i128 + addend as i128 - p as i128) as i32;
                            let off = loc_off as usize;
                            if off+4 <= self.data_bytes.len() {
                                let mut cur = Cursor::new(&mut self.data_bytes[off..off+4]);
                                if self.little_endian {
                                    cur.write_i32::<LittleEndian>(val).map_err(ElfError::Io)?;
                                } else {
                                    cur.write_i32::<BigEndian>(val).map_err(ElfError::Io)?;
                                }
                            } else {
                                tracing::warn!("write out of bounds x86 R_386_PC32 at off {:x}", off);
                            }
                        }
                        other => {
                            tracing::trace!("x86 reloc type {} at {:x} not handled", other, loc_va);
                        }
                    }
                }
                Machine::Unknown(_) => {
                    tracing::warn!("Unknown machine, skipping reloc at {:x}", loc_va);
                }
            }
        }

        Ok(())
    }

    /// Save current image buffer back to file (overwrites)
    pub fn write_image_back(&self) -> Result<(), ElfError> {
        if let Some(p) = &self.path {
            let mut f = File::create(p)?;
            use std::io::Write;
            f.write_all(&self.data_bytes)?;
            Ok(())
        } else {
            Err(ElfError::Parse("no path provided to write back".into()))
        }
    }

    /// Utility: get symbol name by index (if present)
    pub fn get_sym_name(&self, idx: usize) -> Option<String> {
        if self.class == ElfClass::Elf32 {
            if idx < self.symtab32.len() {
                let name_idx = self.symtab32[idx].name_idx as usize;
                if name_idx < self.strtab.len() {
                    let mut end = name_idx;
                    while end < self.strtab.len() && self.strtab[end] != 0 {
                        end += 1;
                    }
                    return Some(String::from_utf8_lossy(&self.strtab[name_idx..end]).to_string());
                }
            }
        } else if idx < self.symtab64.len() {
            let name_idx = self.symtab64[idx].name_idx as usize;
            if name_idx < self.strtab.len() {
                let mut end = name_idx;
                while end < self.strtab.len() && self.strtab[end] != 0 {
                    end += 1;
                }
                return Some(String::from_utf8_lossy(&self.strtab[name_idx..end]).to_string());
            }
        }
        None
    }

    pub fn map_vatr(&self, va: u64) -> Result<u32, ElfError> {
        self.try_map_vatr(va)
            .ok_or(ElfError::FailedToMapVirtualAddress)
    }

    pub fn try_map_vatr(&self, va: u64) -> Option<u32> {
        let mut ui_addr = va;

        // 如果是32位ELF，需要丢弃高位，避免溢出
        if self.class == ElfClass::Elf32 {
            ui_addr &= 0xffff_ffff;
        }

        match self.class {
            ElfClass::Elf32 => {
                for ph in &self.phdrs32 {
                    // 确保 ui_addr 落在 segment 文件区间
                    let start = ph.p_vaddr as u64;
                    let end = start + ph.p_filesz as u64;
                    if ui_addr >= start && ui_addr <= end {
                        let base = (ph.p_vaddr as u64).wrapping_sub(ph.p_offset as u64);
                        let off = ui_addr.wrapping_sub(base);
                        return Some(off as u32);
                    }
                }
                None
            }
            ElfClass::Elf64 => {
                for ph in &self.phdrs64 {
                    let start = ph.p_vaddr;
                    let end = start + ph.p_filesz;
                    if ui_addr >= start && ui_addr <= end {
                        let base = ph.p_vaddr.wrapping_sub(ph.p_offset);
                        let off = ui_addr.wrapping_sub(base);
                        return Some(off as u32);
                    }
                }
                None
            }
        }
    }

    pub fn map_offset_to_va(&self, offset: u64) -> Option<u64> {
        // 先检查 exclusions
        let off32 = offset as u32;
        if self
            .reverse_map_exclusions
            .iter()
            .any(|&(s, e)| off32 >= s && off32 <= e)
        {
            return None;
        }

        match self.class {
            ElfClass::Elf32 => {
                for ph in &self.phdrs32 {
                    if ph.p_type != PT_LOAD {
                        continue;
                    }
                    let start = ph.p_offset as u64;
                    let end = ph.p_offset as u64 + ph.p_filesz as u64;
                    if offset >= start && offset < end {
                        let delta = offset - start;
                        return Some(ph.p_vaddr as u64 + delta);
                    }
                }
                None
            }
            ElfClass::Elf64 => {
                for ph in &self.phdrs64 {
                    if ph.p_type != PT_LOAD {
                        continue;
                    }
                    let start = ph.p_offset;
                    let end = ph.p_offset + ph.p_filesz;
                    if offset >= start && offset < end {
                        let delta = offset - start;
                        return Some(ph.p_vaddr + delta);
                    }
                }
                None
            }
        }
    }
}

impl Elf {
    pub fn read_versioned_object<T: VersionedReadable + Default>(
        &mut self,
        addr: u64,
    ) -> Option<T> {
        self.reader.set_position(addr);
        T::read(&mut self.reader, &self.version).ok()
    }

    pub fn read_mapped_versioned_object<T: VersionedReadable + Default>(
        &mut self,
        addr: u64,
    ) -> Result<T, ElfError> {
        match self.read_versioned_object(self.map_vatr(addr)? as u64) {
            Some(value) => Ok(value),
            None => Err(ElfError::InvalidAddress(addr)),
        }
    }

    pub fn read_mapped_uword_array(
        &mut self,
        addr: u64,
        count: usize,
    ) -> Result<Vec<u64>, ElfError> {
        self.reader.set_position(self.map_vatr(addr)? as u64);
        let mut arr = Vec::with_capacity(count);
        for _ in 0..count {
            arr.push(self.reader.read_nuint()?);
        }
        Ok(arr)
    }

    pub fn read_mapped_versioned_object_pointer_array<T: VersionedReadable + Default>(
        &mut self,
        addr: u64,
        count: usize,
    ) -> Result<Vec<T>, ElfError> {
        let pointers = self.read_mapped_uword_array(addr, count)?;
        let mut arr = Vec::with_capacity(count);
        for ptr in pointers {
            arr.push(self.read_mapped_versioned_object(ptr)?);
        }
        Ok(arr)
    }

    pub fn read_mapped_null_terminated_string(&mut self, addr: u64) -> Result<String, ElfError> {
        let mapped_addr = self.map_vatr(addr)?;
        Ok(self.reader.read_null_terminated_string(mapped_addr))
    }

    pub fn read_mapped_primitive_array<T: VersionedReadable + Default>(
        &mut self,
        addr: u64,
        count: usize,
    ) -> Result<Vec<T>, ElfError> {
        let mapped_addr = self.map_vatr(addr)?;
        Ok(self
            .reader
            .read_primitive_array(mapped_addr as i32, count as i32)?)
    }

    pub fn read_mapped_word_array(
        &mut self,
        addr: u64,
        count: usize,
    ) -> Result<Vec<u64>, ElfError> {
        if count > 0 {
            let mapped_addr = self.map_vatr(addr)?;
            self.read_mapped_primitive_array(mapped_addr.into(), count)
        } else {
            Ok(Vec::new())
        }
    }

    pub fn read_word(&mut self, addr: u64) -> u32 {
        self.reader.set_position(addr);
        self.reader.read_u32().unwrap_or(0)
    }

    pub fn read_mapped_word(&mut self, addr: u64) -> u32 {
        self.read_word(self.map_vatr(addr).unwrap_or(0) as u64)
    }

    pub fn read_mapped_versioned_object_array<T: VersionedReadable + Default>(
        &mut self,
        addr: u64,
        count: usize,
    ) -> Result<Vec<T>, ElfError> {
        let mapped_addr = self.map_vatr(addr)?;
        Ok(self
            .reader
            .read_versioned_object_array(mapped_addr as i32, count)?)
    }
}

#[cfg(test)]
mod tests {
    use crate::{Elf, ElfClass, Machine};

    #[test]
    fn load() {
        let target_file = test_utils::workspace_test_file("libil2cpp.so");
        let mut elf = Elf::from_file(&target_file).unwrap();

        elf.parse_dynamic_and_symtab().unwrap();
        elf.apply_relocations_to_image(Some(0x0)).unwrap();

        assert!(elf.class == ElfClass::Elf64);
        assert!(elf.machine == Machine::AARCH64);
        assert_eq!(elf.phdrs64.len() + elf.phdrs32.len(), 11);
        assert_eq!(elf.shdrs64.len() + elf.shdrs32.len(), 24);
        assert_eq!(elf.dyn_entries.len(), 27);
        assert_eq!(elf.rels.len(), 979238);
    }
}
