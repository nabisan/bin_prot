use std::error::Error;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadError {
    Short,
    IntCode(u8),
    NegInt8,
    IntOverflow,
    Nat0Code(u8),
    Nat0Overflow,
    UnitCode(u8),
    BoolCode(u8),
    OptionCode(u8),
    SumTag { ty: &'static str, tag: u16 },
    Utf8,
    EmptyType(&'static str),
    Depth { ty: &'static str, max: usize },
    Trailing { used: usize, len: usize },
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReadError::Short => f.write_str("input ended inside a value"),
            ReadError::IntCode(b) => write!(f, "unknown int code {b:#04x}"),
            ReadError::NegInt8 => f.write_str("negative int8 code with a non-negative value"),
            ReadError::IntOverflow => f.write_str("int does not fit the type"),
            ReadError::Nat0Code(b) => write!(f, "unknown nat0 code {b:#04x}"),
            ReadError::Nat0Overflow => f.write_str("nat0 does not fit usize"),
            ReadError::UnitCode(b) => write!(f, "unit byte {b:#04x}"),
            ReadError::BoolCode(b) => write!(f, "bool byte {b:#04x}"),
            ReadError::OptionCode(b) => write!(f, "option byte {b:#04x}"),
            ReadError::SumTag { ty, tag } => write!(f, "tag {tag} out of range for {ty}"),
            ReadError::Utf8 => f.write_str("string is not UTF-8"),
            ReadError::EmptyType(ty) => write!(f, "{ty} has no values"),
            ReadError::Depth { ty, max } => write!(f, "{ty} nested deeper than {max}"),
            ReadError::Trailing { used, len } => write!(f, "value used {used} of {len} bytes"),
        }
    }
}

impl Error for ReadError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Full;

impl fmt::Display for Full {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("output buffer too small")
    }
}

impl Error for Full {}
