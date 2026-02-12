use get_size2::GetSize;
use versioned_serialization::VersionedStruct;

use crate::StringIndex;

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct PublicKeyToken([u8; 8]);

#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]
#[repr(C)]
pub struct Il2CppAssemblyNameDefinition {
    pub name_index: StringIndex,
    pub culture_index: StringIndex,
    #[version_condition(less_than = "24.3")]
    pub hash_value_index: i32,
    pub public_key_index: StringIndex,
    // [FieldOffset(44)]
    // [VersionCondition(LessThan = "15.0")]
    // [CustomSerialization("reader.ReadPrimitive<PublicKeyToken>();", "8")]
    // private PublicKeyToken _legacyPublicKeyToken;
    pub hash_alg: u32,
    pub hash_len: i32,
    pub flags: u32,
    pub major: i32,
    pub minor: i32,
    pub build: i32,
    pub revision: i32,
    pub public_key_token: PublicKeyToken,
}
