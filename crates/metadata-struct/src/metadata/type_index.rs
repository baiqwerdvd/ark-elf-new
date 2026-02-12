use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct TypeIndex(pub i32);

impl From<i32> for TypeIndex {
    fn from(value: i32) -> Self {
        Self(value)
    }
}
