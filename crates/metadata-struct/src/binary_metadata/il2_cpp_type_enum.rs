use std::convert::TryFrom;

use get_size2::GetSize;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, GetSize)]
pub enum Il2CppTypeEnum {
    Il2cppTypeEnd = 0,
    Il2cppTypeVoid = 1,
    Il2cppTypeBoolean = 2,
    Il2cppTypeChar = 3,
    Il2cppTypeI1 = 4,
    Il2cppTypeU1 = 5,
    Il2cppTypeI2 = 6,
    Il2cppTypeU2 = 7,
    Il2cppTypeI4 = 8,
    Il2cppTypeU4 = 9,
    Il2cppTypeI8 = 10,
    Il2cppTypeU8 = 11,
    Il2cppTypeR4 = 12,
    Il2cppTypeR8 = 13,
    Il2cppTypeString = 14,
    Il2cppTypePtr = 15,
    Il2cppTypeByref = 16,
    Il2cppTypeValuetype = 17,
    Il2cppTypeClass = 18,
    Il2cppTypeVar = 19,
    Il2cppTypeArray = 20,
    Il2cppTypeGenericinst = 21,
    Il2cppTypeTypedbyref = 22,
    Il2cppTypeI = 0x18,
    Il2cppTypeU = 0x19,
    Il2cppTypeFnptr = 0x1b,
    Il2cppTypeObject = 0x1c,
    Il2cppTypeSzarray = 0x1d,
    Il2cppTypeMvar = 0x1e,
    Il2cppTypeCmodReqd = 0x1f,
    Il2cppTypeCmodOpt = 0x20,
    Il2cppTypeInternal = 0x21,

    Il2cppTypeModifier = 0x40,
    Il2cppTypeSentinel = 0x41,
    Il2cppTypePinned = 0x45,

    Il2cppTypeEnum = 0x55,
    Il2cppTypeIl2cppTypeIndex = 0xff,
}

impl Il2CppTypeEnum {
    /// 对应 C# 的 IsTypeDefinitionEnum 扩展方法
    pub fn is_type_definition_enum(self) -> bool {
        matches!(
            self,
            Il2CppTypeEnum::Il2cppTypeVoid
                | Il2CppTypeEnum::Il2cppTypeBoolean
                | Il2CppTypeEnum::Il2cppTypeChar
                | Il2CppTypeEnum::Il2cppTypeI1
                | Il2CppTypeEnum::Il2cppTypeU1
                | Il2CppTypeEnum::Il2cppTypeI2
                | Il2CppTypeEnum::Il2cppTypeU2
                | Il2CppTypeEnum::Il2cppTypeI4
                | Il2CppTypeEnum::Il2cppTypeU4
                | Il2CppTypeEnum::Il2cppTypeI8
                | Il2CppTypeEnum::Il2cppTypeU8
                | Il2CppTypeEnum::Il2cppTypeR4
                | Il2CppTypeEnum::Il2cppTypeR8
                | Il2CppTypeEnum::Il2cppTypeString
                | Il2CppTypeEnum::Il2cppTypeValuetype
                | Il2CppTypeEnum::Il2cppTypeClass
                | Il2CppTypeEnum::Il2cppTypeI
                | Il2CppTypeEnum::Il2cppTypeU
                | Il2CppTypeEnum::Il2cppTypeObject
                | Il2CppTypeEnum::Il2cppTypeTypedbyref
        )
    }

    /// 对应 C# 的 IsGenericParameterEnum 扩展方法
    pub fn is_generic_parameter_enum(self) -> bool {
        matches!(
            self,
            Il2CppTypeEnum::Il2cppTypeVar | Il2CppTypeEnum::Il2cppTypeMvar
        )
    }

    /// 可选：方便地把原始 byte 值读成 enum（未知值返回 None）
    pub fn from_u8(value: u8) -> Option<Self> {
        Il2CppTypeEnum::try_from(value).ok()
    }
}

/// 从 u8 尝试转换到枚举；如果是未知值则返回 Err(value)
impl TryFrom<u8> for Il2CppTypeEnum {
    type Error = u8;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Il2CppTypeEnum::Il2cppTypeEnd),
            1 => Ok(Il2CppTypeEnum::Il2cppTypeVoid),
            2 => Ok(Il2CppTypeEnum::Il2cppTypeBoolean),
            3 => Ok(Il2CppTypeEnum::Il2cppTypeChar),
            4 => Ok(Il2CppTypeEnum::Il2cppTypeI1),
            5 => Ok(Il2CppTypeEnum::Il2cppTypeU1),
            6 => Ok(Il2CppTypeEnum::Il2cppTypeI2),
            7 => Ok(Il2CppTypeEnum::Il2cppTypeU2),
            8 => Ok(Il2CppTypeEnum::Il2cppTypeI4),
            9 => Ok(Il2CppTypeEnum::Il2cppTypeU4),
            10 => Ok(Il2CppTypeEnum::Il2cppTypeI8),
            11 => Ok(Il2CppTypeEnum::Il2cppTypeU8),
            12 => Ok(Il2CppTypeEnum::Il2cppTypeR4),
            13 => Ok(Il2CppTypeEnum::Il2cppTypeR8),
            14 => Ok(Il2CppTypeEnum::Il2cppTypeString),
            15 => Ok(Il2CppTypeEnum::Il2cppTypePtr),
            16 => Ok(Il2CppTypeEnum::Il2cppTypeByref),
            17 => Ok(Il2CppTypeEnum::Il2cppTypeValuetype),
            18 => Ok(Il2CppTypeEnum::Il2cppTypeClass),
            19 => Ok(Il2CppTypeEnum::Il2cppTypeVar),
            20 => Ok(Il2CppTypeEnum::Il2cppTypeArray),
            21 => Ok(Il2CppTypeEnum::Il2cppTypeGenericinst),
            22 => Ok(Il2CppTypeEnum::Il2cppTypeTypedbyref),
            0x18 => Ok(Il2CppTypeEnum::Il2cppTypeI),
            0x19 => Ok(Il2CppTypeEnum::Il2cppTypeU),
            0x1b => Ok(Il2CppTypeEnum::Il2cppTypeFnptr),
            0x1c => Ok(Il2CppTypeEnum::Il2cppTypeObject),
            0x1d => Ok(Il2CppTypeEnum::Il2cppTypeSzarray),
            0x1e => Ok(Il2CppTypeEnum::Il2cppTypeMvar),
            0x1f => Ok(Il2CppTypeEnum::Il2cppTypeCmodReqd),
            0x20 => Ok(Il2CppTypeEnum::Il2cppTypeCmodOpt),
            0x21 => Ok(Il2CppTypeEnum::Il2cppTypeInternal),
            0x40 => Ok(Il2CppTypeEnum::Il2cppTypeModifier),
            0x41 => Ok(Il2CppTypeEnum::Il2cppTypeSentinel),
            0x45 => Ok(Il2CppTypeEnum::Il2cppTypePinned),
            0x55 => Ok(Il2CppTypeEnum::Il2cppTypeEnum),
            0xff => Ok(Il2CppTypeEnum::Il2cppTypeIl2cppTypeIndex),
            other => Err(other),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_type_definition_enum() {
        assert!(Il2CppTypeEnum::Il2cppTypeVoid.is_type_definition_enum());
        assert!(Il2CppTypeEnum::Il2cppTypeR8.is_type_definition_enum());
        assert!(!Il2CppTypeEnum::Il2cppTypePtr.is_type_definition_enum());
    }

    #[test]
    fn test_is_generic_parameter_enum() {
        assert!(Il2CppTypeEnum::Il2cppTypeVar.is_generic_parameter_enum());
        assert!(Il2CppTypeEnum::Il2cppTypeMvar.is_generic_parameter_enum());
        assert!(!Il2CppTypeEnum::Il2cppTypeI.is_generic_parameter_enum());
    }

    #[test]
    fn try_from_u8() {
        assert_eq!(
            Il2CppTypeEnum::try_from(1).unwrap(),
            Il2CppTypeEnum::Il2cppTypeVoid
        );
        assert!(Il2CppTypeEnum::try_from(0xfe).is_err());
    }
}
