mod pointer;
mod primitive_pointer;
mod struct_reader;
mod struct_version;

pub use struct_reader::BinaryReader;
pub use struct_reader::BinaryReaderError;
pub use struct_reader::VersionedReadable;

pub use struct_version::StructVersion;

pub use versioned_serialization_derive::VersionedStruct;

pub use pointer::Pointer;
pub use primitive_pointer::PrimitivePointer;

#[allow(non_snake_case)]
pub mod MetadataVersion {
    use crate::StructVersion;

    pub const V160: StructVersion = StructVersion::new(16, 0, None);

    pub const V190: StructVersion = StructVersion::new(19, 0, None);

    pub const V210: StructVersion = StructVersion::new(21, 0, None);
    pub const V220: StructVersion = StructVersion::new(22, 0, None);

    pub const V240: StructVersion = StructVersion::new(24, 0, None);
    pub const V241: StructVersion = StructVersion::new(24, 1, None);
    pub const V242: StructVersion = StructVersion::new(24, 2, None);
    pub const V243: StructVersion = StructVersion::new(24, 3, None);
    pub const V244: StructVersion = StructVersion::new(24, 4, None);
    pub const V245: StructVersion = StructVersion::new(24, 5, None);

    pub const V270: StructVersion = StructVersion::new(27, 0, None);
    pub const V271: StructVersion = StructVersion::new(27, 1, None);
    pub const V272: StructVersion = StructVersion::new(27, 2, None);

    // These two versions have two variations:
    pub const V290: StructVersion = StructVersion::new(29, 0, None);
    pub const V310: StructVersion = StructVersion::new(31, 0, None);

    // No tag - 29.0/31.0
    pub const TAG_2022: &str = "2022"; // 29.1/31.1

    // Unity 6000.3.0a2
    pub const V350: StructVersion = StructVersion::new(35, 0, None);

    // Unity 6000.3.0a5
    pub const V380: StructVersion = StructVersion::new(38, 0, None);
}
