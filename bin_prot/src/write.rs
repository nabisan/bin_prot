use crate::{Full, INT16, INT32, INT64, NEG_INT8};

pub trait BinWrite {
    fn size(&self) -> usize;
    fn write(&self, w: &mut Writer<'_>) -> Result<(), Full>;
}

#[derive(Debug)]
pub struct Writer<'b> {
    buf: &'b mut [u8],
    pos: usize,
}

impl<'b> Writer<'b> {
    pub fn new(buf: &'b mut [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    pub fn pos(&self) -> usize {
        self.pos
    }

    pub fn bytes(&mut self, b: &[u8]) -> Result<(), Full> {
        let end = self.pos + b.len();
        self.buf
            .get_mut(self.pos..end)
            .ok_or(Full)?
            .copy_from_slice(b);
        self.pos = end;
        Ok(())
    }

    pub fn u8(&mut self, b: u8) -> Result<(), Full> {
        self.bytes(&[b])
    }

    fn coded(&mut self, code: u8, b: &[u8]) -> Result<(), Full> {
        let end = self.pos + 1 + b.len();
        let out = self.buf.get_mut(self.pos..end).ok_or(Full)?;
        out[0] = code;
        out[1..].copy_from_slice(b);
        self.pos = end;
        Ok(())
    }

    pub fn nat0(&mut self, n: u64) -> Result<(), Full> {
        let b = n.to_le_bytes();
        match n {
            ..0x80 => self.bytes(&b[..1]),
            0x80..0x1_0000 => self.coded(INT16, &b[..2]),
            0x1_0000..0x1_0000_0000 => self.coded(INT32, &b[..4]),
            _ => self.coded(INT64, &b),
        }
    }

    pub fn int(&mut self, n: i64) -> Result<(), Full> {
        let b = n.to_le_bytes();
        match n {
            0..0x80 => self.bytes(&b[..1]),
            -0x80..0 => self.coded(NEG_INT8, &b[..1]),
            -0x8000..-0x80 | 0x80..0x8000 => self.coded(INT16, &b[..2]),
            -0x8000_0000..-0x8000 | 0x8000..0x8000_0000 => self.coded(INT32, &b[..4]),
            _ => self.coded(INT64, &b),
        }
    }

    pub fn f64(&mut self, x: f64) -> Result<(), Full> {
        self.bytes(&x.to_le_bytes())
    }
}

pub(crate) fn nat0_size(n: u64) -> usize {
    match n {
        ..0x80 => 1,
        0x80..0x1_0000 => 3,
        0x1_0000..0x1_0000_0000 => 5,
        _ => 9,
    }
}

pub(crate) fn int_size(n: i64) -> usize {
    match n {
        0..0x80 => 1,
        -0x80..0 => 2,
        -0x8000..-0x80 | 0x80..0x8000 => 3,
        -0x8000_0000..-0x8000 | 0x8000..0x8000_0000 => 5,
        _ => 9,
    }
}
