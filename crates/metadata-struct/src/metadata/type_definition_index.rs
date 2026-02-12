use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct TypeDefinitionIndex(pub i32);

impl PartialEq<usize> for TypeDefinitionIndex {
    fn eq(&self, other: &usize) -> bool {
        self.0 as usize == *other
    }
}

impl PartialOrd<usize> for TypeDefinitionIndex {
    fn partial_cmp(&self, other: &usize) -> Option<std::cmp::Ordering> {
        (self.0 as usize).partial_cmp(other)
    }
}
