use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

#[derive(
    Debug,
    Default,
    Clone,
    VersionedStruct,
    serde::Serialize,
    serde::Deserialize,
    Eq,
    PartialEq,
    Hash,
    GetSize,
)]
#[repr(C)]
pub struct MethodIndex(pub i32);

impl From<i32> for MethodIndex {
    fn from(value: i32) -> Self {
        Self(value)
    }
}
