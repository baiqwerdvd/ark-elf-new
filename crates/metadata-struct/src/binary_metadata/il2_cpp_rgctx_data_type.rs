use get_size2::GetSize;
use num_derive::FromPrimitive;
use versioned_serialization::VersionedStruct;

#[derive(
    Clone,
    Debug,
    Default,
    VersionedStruct,
    FromPrimitive,
    serde::Serialize,
    serde::Deserialize,
    GetSize,
)]
#[repr(u64)]
pub enum Il2CppRgctxDataType {
    #[default]
    Il2cppRgctxDataInvalid,
    Il2cppRgctxDataType,
    Il2cppRgctxDataClass,
    Il2cppRgctxDataMethod,
    Il2cppRgctxDataArray,
    Il2cppRgctxDataConstrained,
}
