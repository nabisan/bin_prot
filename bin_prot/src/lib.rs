//! ```compile_fail
//! #[derive(bin_prot::BinIo)]
//! union U { a: u32, b: f32 }
//! ```
//!
//! ```compile_fail
//! #[derive(bin_prot::BinIo)]
//! struct W<T> where T: Copy { v: T }
//! ```
//!
//! ```compile_fail
//! #[derive(bin_prot::BinIo)]
//! #[bin_prot(annotate = 3)]
//! struct Px(i64);
//! ```
//!
//! ```compile_fail
//! struct Order;
//! #[derive(bin_prot::BinIo)]
//! struct Fill { order: Order }
//! ```

#![forbid(unsafe_code)]

mod error;
pub mod frame;
mod impls;
mod md5;
mod read;
mod shape;
mod write;

pub use bin_prot_derive::BinIo;
pub use error::{Full, ReadError};
pub use impls::{ByteBuf, Bytes};
pub use read::{BinRead, Reader};
pub use shape::{BinShape, Digest, Param, Shape, digest};
pub use write::{BinWrite, Writer};

const NEG_INT8: u8 = 0xff;
const INT16: u8 = 0xfe;
const INT32: u8 = 0xfd;
const INT64: u8 = 0xfc;

pub fn to_vec<T: BinWrite + ?Sized>(v: &T) -> Vec<u8> {
    let mut buf = vec![0; v.size()];
    v.write(&mut Writer::new(&mut buf))
        .expect("size() is exact");
    buf
}

pub fn from_slice<'a, T: BinRead<'a>>(buf: &'a [u8]) -> Result<T, ReadError> {
    let mut r = Reader::new(buf);
    let v = T::read(&mut r)?;
    match r.remaining() {
        0 => Ok(v),
        _ => Err(ReadError::Trailing {
            used: r.pos(),
            len: buf.len(),
        }),
    }
}
