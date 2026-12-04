use binrw::{binrw, NullString};

#[binrw]
#[derive(Debug, Clone)]
pub struct MyNullString {
    #[br(try_map = |s: NullString| String::from_utf8(s.0))]
    #[bw(map = |s| NullString::from(s.as_str()))]
    value: String,
}

impl From<String> for MyNullString {
    fn from(value: String) -> Self {
        MyNullString { value }
    }
}

impl From<MyNullString> for String {
    fn from(value: MyNullString) -> Self {
        value.value
    }
}

impl serde::Serialize for MyNullString {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.value)
    }
}
