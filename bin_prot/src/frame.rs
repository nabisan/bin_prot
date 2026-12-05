use std::error::Error;
use std::fmt;
use std::io::{self, Read};

use crate::{BinWrite, Writer};

pub const HEADER: usize = 8;

#[derive(Debug)]
pub enum FrameError {
    Io(io::Error),
    TooLarge { len: u64, max: usize },
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Io(e) => write!(f, "frame read failed: {e}"),
            FrameError::TooLarge { len, max } => write!(f, "frame of {len} bytes exceeds {max}"),
        }
    }
}

impl Error for FrameError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            FrameError::Io(e) => Some(e),
            FrameError::TooLarge { .. } => None,
        }
    }
}

impl From<io::Error> for FrameError {
    fn from(e: io::Error) -> Self {
        FrameError::Io(e)
    }
}

pub fn write<T: BinWrite + ?Sized>(v: &T, out: &mut Vec<u8>) {
    let len = v.size();
    let start = out.len();
    out.resize(start + HEADER + len, 0);
    out[start..start + HEADER].copy_from_slice(&(len as u64).to_le_bytes());
    v.write(&mut Writer::new(&mut out[start + HEADER..]))
        .expect("size() is exact");
}

pub fn read_from<'b>(
    r: &mut (impl Read + ?Sized),
    buf: &'b mut Vec<u8>,
    max: usize,
) -> Result<Option<&'b [u8]>, FrameError> {
    let mut header = [0; HEADER];
    let mut got = 0;
    while got < HEADER {
        match r.read(&mut header[got..]) {
            Ok(0) if got == 0 => return Ok(None),
            Ok(0) => return Err(io::Error::from(io::ErrorKind::UnexpectedEof).into()),
            Ok(n) => got += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e.into()),
        }
    }
    let len = u64::from_le_bytes(header);
    let n = usize::try_from(len)
        .ok()
        .filter(|&n| n <= max)
        .ok_or(FrameError::TooLarge { len, max })?;
    buf.clear();
    buf.resize(n, 0);
    r.read_exact(buf)?;
    Ok(Some(buf))
}
