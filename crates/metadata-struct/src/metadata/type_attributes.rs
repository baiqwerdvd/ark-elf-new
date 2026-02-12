use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
pub struct TypeAttributes(pub u32);

impl TypeAttributes {
    pub fn flags(&self) -> TypeAttributesFlags {
        TypeAttributesFlags::from_bits_truncate(self.0)
    }
}

bitflags::bitflags! {
    pub struct TypeAttributesFlags: u32 {
        const AnsiClass = 0;
        const AutoLayout = 0;
        const Class = 0;
        const NotPublic = 0;
        const Public = 1;
    }
}
