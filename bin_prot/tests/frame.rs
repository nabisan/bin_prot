use std::io::{self, Cursor, Read};

use bin_prot::frame::{self, FrameError};
use bin_prot::{ReadError, from_slice};

struct OneByte<R>(R);

impl<R: Read> Read for OneByte<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = buf.len().min(1);
        self.0.read(&mut buf[..n])
    }
}

fn frames() -> Vec<u8> {
    let mut out = Vec::new();
    frame::write(&(1i64, "IEX"), &mut out);
    frame::write(&(2i64, "XOM"), &mut out);
    out
}

#[test]
fn reads_frames_until_a_clean_end() {
    let bytes = frames();
    for r in [
        &mut Cursor::new(&bytes) as &mut dyn Read,
        &mut OneByte(Cursor::new(&bytes)),
    ] {
        let mut buf = Vec::new();
        let mut seen = Vec::new();
        while let Some(payload) = frame::read_from(r, &mut buf, 64).expect("frame") {
            let (n, venue): (i64, &str) = from_slice(payload).expect("payload");
            seen.push((n, venue.to_owned()));
        }
        assert_eq!(seen, [(1, "IEX".to_owned()), (2, "XOM".to_owned())]);
    }
}

#[test]
fn end_of_input_inside_a_frame_is_an_error() {
    let bytes = frames();
    let mut buf = Vec::new();
    for cut in [3, 8, 10] {
        let err = frame::read_from(&mut Cursor::new(&bytes[..cut]), &mut buf, 64).expect_err("cut");
        assert!(
            matches!(err, FrameError::Io(ref e) if e.kind() == io::ErrorKind::UnexpectedEof),
            "{cut}: {err}"
        );
    }
}

#[test]
fn length_over_max_is_refused() {
    let bytes = frames();
    let mut buf = Vec::new();
    let err = frame::read_from(&mut Cursor::new(&bytes), &mut buf, 4).expect_err("too large");
    assert!(
        matches!(err, FrameError::TooLarge { len: 5, max: 4 }),
        "{err}"
    );
    assert_eq!(buf.len(), 0);
}

#[test]
fn payload_longer_than_its_value_is_trailing() {
    let mut out = Vec::new();
    frame::write(&(7u8, 8u8), &mut out);
    let mut buf = Vec::new();
    let payload = frame::read_from(&mut Cursor::new(&out), &mut buf, 64)
        .expect("io")
        .expect("frame");
    assert_eq!(
        from_slice::<u8>(payload),
        Err(ReadError::Trailing { used: 1, len: 2 })
    );
}
