use crate::{INT16, INT32, INT64, NEG_INT8, ReadError};

pub trait BinRead<'a>: Sized {
    fn read(r: &mut Reader<'a>) -> Result<Self, ReadError>;
}

#[derive(Debug)]
pub struct Reader<'a> {
nnn    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    pub fn pos(&self) -> usize {
        self.pos
    }

    pub fn remaining(&self) -> usize {
        self.buf.len() - self.pos
    }

    pub fn take(&mut self, n: usize) -> Result<&'a [u8], ReadError> {
        if n > self.remaining() {
            return Err(ReadError::Short);
        }
        let b = &self.buf[self.pos..self.pos + n];
        self.pos += n;
        Ok(b)
    }

    pub fn u8(&mut self) -> Result<u8, ReadError> {
        Ok(self.take(1)?[0])
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], ReadError> {
        let mut a = [0; N];
        a.copy_from_slice(self.take(N)?);
        Ok(a)
    }

    fn whole<T>(
        &mut self,
        f: impl FnOnce(&mut Self) -> Result<T, ReadError>,
    ) -> Result<T, ReadError> {
        let start = self.pos;
        let v = f(self);
        if v.is_err() {
            self.pos = start;
        }
        v
    }

    pub fn nat0(&mut self) -> Result<u64, ReadError> {
        self.whole(|r| match r.u8()? {
            b @ ..0x80 => Ok(u64::from(b)),
            INT16 => Ok(u64::from(u16::from_le_bytes(r.array()?))),
            INT32 => Ok(u64::from(u32::from_le_bytes(r.array()?))),
            INT64 => Ok(u64::from_le_bytes(r.array()?)),
            b => Err(ReadError::Nat0Code(b)),
        })
    }

    pub fn int(&mut self) -> Result<i64, ReadError> {
        self.whole(|r| match r.u8()? {
            b @ ..0x80 => Ok(i64::from(b)),
            NEG_INT8 => match i8::from_le_bytes(r.array()?) {
                n @ ..0 => Ok(i64::from(n)),
                _ => Err(ReadError::NegInt8),
            },
            INT16 => Ok(i64::from(i16::from_le_bytes(r.array()?))),
            INT32 => Ok(i64::from(i32::from_le_bytes(r.array()?))),
            INT64 => Ok(i64::from_le_bytes(r.array()?)),
            b => Err(ReadError::IntCode(b)),
        })
    }

    pub fn f64(&mut self) -> Result<f64, ReadError> {
        Ok(f64::from_le_bytes(self.array()?))
    }
}
