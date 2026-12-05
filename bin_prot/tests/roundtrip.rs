use std::fmt::Debug;

use bin_prot::{
    BinIo, BinRead, BinWrite, ByteBuf, Bytes, Full, ReadError, Reader, Writer, from_slice, to_vec,
};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn int(&mut self) -> i64 {
        self.next().cast_signed() >> (self.next() % 64)
    }

    fn below(&mut self, n: u64) -> usize {
        usize::try_from(self.next() % n).expect("small")
    }

    fn text(&mut self) -> String {
        let n = self.below(40);
        (0..n)
            .map(|_| ['a', 'Z', '0', ' ', 'é', '€', '𝄞'][self.below(7)])
            .collect()
    }
}

#[derive(BinIo, Debug, PartialEq)]
enum Side {
    Buy,
    Sell,
}

#[derive(BinIo, Debug, PartialEq)]
struct Order {
    id: u64,
    px: i64,
    qty: i32,
    side: Side,
    tags: Vec<String>,
    parent: Option<Box<Order>>,
    level: (u8, u16),
    note: ByteBuf,
}

fn order(rng: &mut Rng, depth: u32) -> Order {
    Order {
        id: rng.next(),
        px: rng.int(),
        qty: i32::try_from(rng.int() >> 32).expect("shifted"),
        side: if rng.next().is_multiple_of(2) {
            Side::Buy
        } else {
            Side::Sell
        },
        tags: (0..rng.below(4)).map(|_| rng.text()).collect(),
        parent: (depth < 3 && rng.next().is_multiple_of(2))
            .then(|| Box::new(order(rng, depth + 1))),
        level: (
            u8::try_from(rng.below(256)).expect("u8"),
            u16::try_from(rng.below(65536)).expect("u16"),
        ),
        note: ByteBuf(
            (0..rng.below(20))
                .map(|_| u8::try_from(rng.below(256)).expect("u8"))
                .collect(),
        ),
    }
}

fn round_trip<'a, T>(v: &T, buf: &'a mut Vec<u8>)
where
    T: BinWrite + BinRead<'a> + PartialEq + Debug,
{
    *buf = to_vec(v);
    assert_eq!(v.size(), buf.len());
    let bytes: &'a [u8] = buf;
    assert_eq!(&from_slice::<T>(bytes).expect("read back"), v);
    for end in 0..bytes.len() {
        assert_eq!(
            from_slice::<T>(&bytes[..end]),
            Err(ReadError::Short),
            "{v:?} cut at {end}"
        );
    }
}

#[test]
fn sampled_values_round_trip() {
    let mut rng = Rng(1);
    let mut buf = Vec::new();
    for _ in 0..5_000 {
        round_trip(&rng.int(), &mut buf);
        round_trip(&rng.next(), &mut buf);
        round_trip(
            &usize::try_from(rng.next() >> (rng.next() % 64)).expect("64-bit"),
            &mut buf,
        );
        round_trip(&f64::from_bits(rng.next()).max(f64::MIN), &mut buf);
        round_trip(&rng.text(), &mut buf);
        round_trip(
            &(0..rng.below(10)).map(|_| rng.int()).collect::<Vec<_>>(),
            &mut buf,
        );
        round_trip(&order(&mut rng, 0), &mut buf);
    }
}

#[test]
fn borrowed_reads_point_into_the_input() {
    let bytes = to_vec(&("IEX", Bytes(&[1, 2, 3])));
    let (venue, raw): (&str, Bytes<'_>) = from_slice(&bytes).expect("read");
    assert_eq!((venue, raw.0), ("IEX", &[1u8, 2, 3][..]));
    assert!(bytes.as_ptr_range().contains(&venue.as_ptr()));
    assert!(bytes.as_ptr_range().contains(&raw.0.as_ptr()));
}

#[test]
fn random_bytes_never_panic() {
    let mut rng = Rng(2);
    for _ in 0..20_000 {
        let bytes: Vec<u8> = (0..rng.below(64))
            .map(|_| u8::try_from(rng.below(256)).expect("u8"))
            .collect();
        let _ = from_slice::<Order>(&bytes);
        let _ = from_slice::<Vec<Vec<i64>>>(&bytes);
        let _ = from_slice::<(String, Option<u32>, bool)>(&bytes);
        let _ = from_slice::<Vec<()>>(&bytes);
    }
}

#[test]
fn huge_length_is_short_before_allocating() {
    let mut bytes = vec![0xfc];
    bytes.extend_from_slice(&u64::MAX.to_le_bytes());
    assert_eq!(from_slice::<Vec<u8>>(&bytes), Err(ReadError::Short));
    assert_eq!(from_slice::<String>(&bytes), Err(ReadError::Short));
}

#[test]
fn read_errors() {
    assert_eq!(
        from_slice::<i8>(&[0xfe, 0x80, 0x00]),
        Err(ReadError::IntOverflow)
    );
    assert_eq!(from_slice::<u8>(&[0xff, 0xff]), Err(ReadError::IntOverflow));
    assert_eq!(
        from_slice::<i32>(&[0xfc, 0, 0, 0, 0, 1, 0, 0, 0]),
        Err(ReadError::IntOverflow)
    );
    assert_eq!(from_slice::<i64>(&[0xff, 0x05]), Err(ReadError::NegInt8));
    assert_eq!(from_slice::<i64>(&[0xff, 0x80]), Ok(-128));
    assert_eq!(from_slice::<i64>(&[0xfe, 0x05, 0x00]), Ok(5));
    assert_eq!(from_slice::<i64>(&[0x80]), Err(ReadError::IntCode(0x80)));
    assert_eq!(from_slice::<usize>(&[0xff]), Err(ReadError::Nat0Code(0xff)));
    assert_eq!(from_slice::<()>(&[1]), Err(ReadError::UnitCode(1)));
    assert_eq!(from_slice::<bool>(&[2]), Err(ReadError::BoolCode(2)));
    assert_eq!(
        from_slice::<Option<u8>>(&[2]),
        Err(ReadError::OptionCode(2))
    );
    assert_eq!(
        from_slice::<Side>(&[2]),
        Err(ReadError::SumTag { ty: "Side", tag: 2 })
    );
    assert_eq!(from_slice::<String>(&[2, 0xc3, 0x28]), Err(ReadError::Utf8));
    assert_eq!(
        from_slice::<u8>(&[1, 0]),
        Err(ReadError::Trailing { used: 1, len: 2 })
    );
    assert_eq!(
        ReadError::SumTag { ty: "Side", tag: 2 }.to_string(),
        "tag 2 out of range for Side"
    );
}

#[test]
fn reader_and_writer_primitives_are_all_or_nothing() {
    let mut r = Reader::new(&[0xfe, 0x01]);
    assert_eq!(r.int(), Err(ReadError::Short));
    assert_eq!(r.pos(), 0);
    assert_eq!(r.nat0(), Err(ReadError::Short));
    assert_eq!(r.pos(), 0);
    assert_eq!(r.take(3), Err(ReadError::Short));
    assert_eq!(r.remaining(), 2);

    let mut buf = [0; 2];
    let mut w = Writer::new(&mut buf);
    assert_eq!(w.int(1000), Err(Full));
    assert_eq!(w.pos(), 0);
    assert_eq!(w.int(7), Ok(()));
    assert_eq!(w.nat0(300), Err(Full));
    assert_eq!(w.pos(), 1);
    assert_eq!(Full.to_string(), "output buffer too small");
}

#[test]
fn writing_into_a_small_buffer_is_full() {
    let mut rng = Rng(3);
    let order = order(&mut rng, 0);
    let mut buf = vec![0; order.size() - 1];
    assert_eq!(order.write(&mut Writer::new(&mut buf)), Err(Full));
    let mut buf = vec![0; order.size()];
    let mut w = Writer::new(&mut buf);
    assert_eq!(order.write(&mut w), Ok(()));
    assert_eq!(w.pos(), order.size());
}
