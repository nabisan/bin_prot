use crate::write::{int_size, nat0_size};
use crate::{BinRead, BinWrite, Full, ReadError, Reader, Writer};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Bytes<'a>(pub &'a [u8]);

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ByteBuf(pub Vec<u8>);

impl BinWrite for () {
    fn size(&self) -> usize {
        1
    }

    fn write(&self, w: &mut Writer<'_>) -> Result<(), Full> {
        w.u8(0)
    }
}

impl BinRead<'_> for () {
    fn read(r: &mut Reader<'_>) -> Result<Self, ReadError> {
        match r.u8()? {
            0 => Ok(()),
            b => Err(ReadError::UnitCode(b)),
        }
    }
}

impl BinWrite for bool {
    fn size(&self) -> usize {
        1
    }

    fn write(&self, w: &mut Writer<'_>) -> Result<(), Full> {
        w.u8(u8::from(*self))
    }
}

impl BinRead<'_> for bool {
    fn read(r: &mut Reader<'_>) -> Result<Self, ReadError> {
        match r.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            b => Err(ReadError::BoolCode(b)),
        }
    }
}

macro_rules! ints {
    ($($t:ty)*) => {$(
        impl BinWrite for $t {
            fn size(&self) -> usize {
                int_size(i64::from(*self))
            }

            fn write(&self, w: &mut Writer<'_>) -> Result<(), Full> {
                w.int(i64::from(*self))
            }
        }

        impl BinRead<'_> for $t {
            fn read(r: &mut Reader<'_>) -> Result<Self, ReadError> {
                <$t>::try_from(r.int()?).map_err(|_| ReadError::IntOverflow)
            }
        }
    )*};
}

ints!(i8 i16 i32 i64 u8 u16 u32);

impl BinWrite for u64 {
    fn size(&self) -> usize {
        int_size(self.cast_signed())
    }

    fn write(&self, w: &mut Writer<'_>) -> Result<(), Full> {
        w.int(self.cast_signed())
    }
}

impl BinRead<'_> for u64 {
    fn read(r: &mut Reader<'_>) -> Result<Self, ReadError> {
        Ok(r.int()?.cast_unsigned())
    }
}

impl BinWrite for usize {
    fn size(&self) -> usize {
        nat0_size(*self as u64)
    }

    fn write(&self, w: &mut Writer<'_>) -> Result<(), Full> {
        w.nat0(*self as u64)
    }
}

impl BinRead<'_> for usize {
    fn read(r: &mut Reader<'_>) -> Result<Self, ReadError> {
        usize::try_from(r.nat0()?).map_err(|_| ReadError::Nat0Overflow)
    }
}

impl BinWrite for f64 {
    fn size(&self) -> usize {
        8
    }

    fn write(&self, w: &mut Writer<'_>) -> Result<(), Full> {
        w.f64(*self)
    }
}

impl BinRead<'_> for f64 {
    fn read(r: &mut Reader<'_>) -> Result<Self, ReadError> {
        r.f64()
    }
}

fn raw_size(b: &[u8]) -> usize {
    b.len().size() + b.len()
}

fn write_raw(b: &[u8], w: &mut Writer<'_>) -> Result<(), Full> {
    b.len().write(w)?;
    w.bytes(b)
}

fn read_raw<'a>(r: &mut Reader<'a>) -> Result<&'a [u8], ReadError> {
    let len = usize::read(r)?;
    r.take(len)
}

impl BinWrite for str {
    fn size(&self) -> usize {
        raw_size(self.as_bytes())
    }

    fn write(&self, w: &mut Writer<'_>) -> Result<(), Full> {
        write_raw(self.as_bytes(), w)
    }
}

impl<'de: 'a, 'a> BinRead<'de> for &'a str {
    fn read(r: &mut Reader<'de>) -> Result<Self, ReadError> {
        std::str::from_utf8(read_raw(r)?).map_err(|_| ReadError::Utf8)
    }
}

impl BinWrite for String {
    fn size(&self) -> usize {
        self.as_str().size()
    }

    fn write(&self, w: &mut Writer<'_>) -> Result<(), Full> {
        self.as_str().write(w)
    }
}

impl BinRead<'_> for String {
    fn read(r: &mut Reader<'_>) -> Result<Self, ReadError> {
        <&str>::read(r).map(str::to_owned)
    }
}

impl BinWrite for Bytes<'_> {
    fn size(&self) -> usize {
        raw_size(self.0)
    }

    fn write(&self, w: &mut Writer<'_>) -> Result<(), Full> {
        write_raw(self.0, w)
    }
}

impl<'de: 'a, 'a> BinRead<'de> for Bytes<'a> {
    fn read(r: &mut Reader<'de>) -> Result<Self, ReadError> {
        read_raw(r).map(Bytes)
    }
}

impl BinWrite for ByteBuf {
    fn size(&self) -> usize {
        raw_size(&self.0)
    }

    fn write(&self, w: &mut Writer<'_>) -> Result<(), Full> {
        write_raw(&self.0, w)
    }
}

impl BinRead<'_> for ByteBuf {
    fn read(r: &mut Reader<'_>) -> Result<Self, ReadError> {
        read_raw(r).map(|b| ByteBuf(b.to_vec()))
    }
}

impl<T: BinWrite> BinWrite for [T] {
    fn size(&self) -> usize {
        self.iter().fold(self.len().size(), |n, v| n + v.size())
    }

    fn write(&self, w: &mut Writer<'_>) -> Result<(), Full> {
        self.len().write(w)?;
        self.iter().try_for_each(|v| v.write(w))
    }
}

impl<T: BinWrite> BinWrite for Vec<T> {
    fn size(&self) -> usize {
        self.as_slice().size()
    }

    fn write(&self, w: &mut Writer<'_>) -> Result<(), Full> {
        self.as_slice().write(w)
    }
}

impl<'de, T: BinRead<'de>> BinRead<'de> for Vec<T> {
    fn read(r: &mut Reader<'de>) -> Result<Self, ReadError> {
        let len = usize::read(r)?;
        if len > r.remaining() {
            return Err(ReadError::Short);
        }
        let mut v = Vec::with_capacity(len);
        for _ in 0..len {
            v.push(T::read(r)?);
        }
        Ok(v)
    }
}

impl<T: BinWrite> BinWrite for Option<T> {
    fn size(&self) -> usize {
        1 + self.as_ref().map_or(0, BinWrite::size)
    }

    fn write(&self, w: &mut Writer<'_>) -> Result<(), Full> {
        match self {
            None => w.u8(0),
            Some(v) => {
                w.u8(1)?;
                v.write(w)
            }
        }
    }
}

impl<'de, T: BinRead<'de>> BinRead<'de> for Option<T> {
    fn read(r: &mut Reader<'de>) -> Result<Self, ReadError> {
        match r.u8()? {
            0 => Ok(None),
            1 => T::read(r).map(Some),
            b => Err(ReadError::OptionCode(b)),
        }
    }
}

impl<T: BinWrite + ?Sized> BinWrite for Box<T> {
    fn size(&self) -> usize {
        (**self).size()
    }

    fn write(&self, w: &mut Writer<'_>) -> Result<(), Full> {
        (**self).write(w)
    }
}

impl<'de, T: BinRead<'de>> BinRead<'de> for Box<T> {
    fn read(r: &mut Reader<'de>) -> Result<Self, ReadError> {
        T::read(r).map(Box::new)
    }
}

impl<T: BinWrite + ?Sized> BinWrite for &T {
    fn size(&self) -> usize {
        (**self).size()
    }

    fn write(&self, w: &mut Writer<'_>) -> Result<(), Full> {
        (**self).write(w)
    }
}

macro_rules! tuples {
    ($(($($t:ident $v:ident),+))*) => {$(
        impl<$($t: BinWrite),+> BinWrite for ($($t,)+) {
            fn size(&self) -> usize {
                let ($($v,)+) = self;
                0 $(+ $v.size())+
            }

            fn write(&self, w: &mut Writer<'_>) -> Result<(), Full> {
                let ($($v,)+) = self;
                $($v.write(w)?;)+
                Ok(())
            }
        }

        impl<'de, $($t: BinRead<'de>),+> BinRead<'de> for ($($t,)+) {
            fn read(r: &mut Reader<'de>) -> Result<Self, ReadError> {
                Ok(($($t::read(r)?,)+))
            }
        }
    )*};
}

tuples! {
    (A a, B b)
    (A a, B b, C c)
    (A a, B b, C c, D d)
    (A a, B b, C c, D d, E e)
    (A a, B b, C c, D d, E e, F f)
}
