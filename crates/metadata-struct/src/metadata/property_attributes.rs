use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
pub struct PropertyAttributes(pub u32);

impl PropertyAttributes {
    pub fn flags(&self) -> PropertyAttributesFlags {
        PropertyAttributesFlags::from_bits_truncate(self.0)
    }
}

bitflags::bitflags! {
    pub struct PropertyAttributesFlags: u32 {
        const None = 0;
        const SpecialName = 512;
        const RTSpecialName = 1024;
        const HasDefault = 4096;
        const Reserved2 = 8192;
        const Reserved3 = 16384;
        const Reserved4 = 32768;
        const ReservedMask = 62464;
    }
}
