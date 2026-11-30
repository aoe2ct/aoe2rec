use binrw::binrw;
use serde::Serialize;

#[binrw]
#[derive(Clone, Default)]
pub struct DeString {
    #[brw(magic = b"\x60\x0A")]
    #[bw(calc(value.len().try_into().unwrap()))]
    length: u16,
    #[br(count = length)]
    value: Vec<u8>,
}

impl From<&DeString> for String {
    fn from(value: &DeString) -> Self {
        std::string::String::from_utf8_lossy(&value.value).to_string()
    }
}

impl From<&String> for DeString {
    fn from(value: &String) -> Self {
        Self {
            value: value.as_bytes().to_vec(),
        }
    }
}

impl From<DeString> for String {
    fn from(val: DeString) -> Self {
        std::string::String::from_utf8_lossy(&val.value).to_string()
    }
}

impl std::fmt::Debug for DeString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", std::string::String::from_utf8_lossy(&self.value))
    }
}

impl Serialize for DeString {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let strvalue = std::string::String::from_utf8_lossy(&self.value);
        serializer.serialize_str(&strvalue)
    }
}
