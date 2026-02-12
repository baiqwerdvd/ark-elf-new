use std::fmt;

use num_derive::FromPrimitive;

#[derive(Debug, Default, FromPrimitive, serde::Serialize, serde::Deserialize)]
#[repr(u32)]
pub enum Il2CppMetadataUsageType {
    #[default]
    Invalid = 0b000,
    TypeInfo = 0b001,
    Il2CppType = 0b010,
    MethodDef = 0b011,
    FieldInfo = 0b100,
    StringLiteral = 0b101,
    MethodRef = 0b110,
    FieldRva = 0b111,
}

impl fmt::Display for Il2CppMetadataUsageType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}
