use binrw::{binrw, BinRead, BinWrite};
use serde::Serialize;
use std::marker::PhantomData;
use std::num::TryFromIntError;

/// Integer type used as the length prefix of a [`LenPrefixedString`].
pub trait LengthPrefix:
    for<'a> BinRead<Args<'a> = ()> + for<'a> BinWrite<Args<'a> = ()> + Copy + 'static
{
    fn to_usize(self) -> usize;
    fn from_usize(len: usize) -> Result<Self, TryFromIntError>;
}

impl LengthPrefix for u16 {
    fn to_usize(self) -> usize {
        self.into()
    }
    fn from_usize(len: usize) -> Result<Self, TryFromIntError> {
        len.try_into()
    }
}

impl LengthPrefix for u32 {
    fn to_usize(self) -> usize {
        self as usize
    }
    fn from_usize(len: usize) -> Result<Self, TryFromIntError> {
        len.try_into()
    }
}

#[binrw]
#[derive(Clone, Default)]
pub struct LenPrefixedString<L: LengthPrefix> {
    #[br(temp)]
    #[bw(try_calc = L::from_usize(value.len()))]
    length: L,
    #[br(count = length.to_usize(), try_map = String::from_utf8)]
    #[bw(map = |s| s.as_bytes())]
    value: String,
    #[brw(ignore)]
    _length: PhantomData<L>,
}

pub type LenString = LenPrefixedString<u32>;
pub type LenString16 = LenPrefixedString<u16>;

impl<L: LengthPrefix> From<&LenPrefixedString<L>> for String {
    fn from(value: &LenPrefixedString<L>) -> Self {
        value.value.clone()
    }
}

impl<L: LengthPrefix> From<LenPrefixedString<L>> for String {
    fn from(value: LenPrefixedString<L>) -> Self {
        value.value
    }
}

impl<L: LengthPrefix> From<String> for LenPrefixedString<L> {
    fn from(value: String) -> Self {
        Self {
            value,
            _length: PhantomData,
        }
    }
}

impl<L: LengthPrefix> std::fmt::Debug for LenPrefixedString<L> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl<L: LengthPrefix> Serialize for LenPrefixedString<L> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.value)
    }
}
