use std::fmt::Debug;

use bin_prot::{BinIo, BinRead, BinWrite, ReadError, from_slice, to_vec};

fn same<'a, T>(v: &T, bytes: &'a [u8])
where
    T: BinWrite + BinRead<'a> + PartialEq + Debug,
{
    assert_eq!(to_vec(v), bytes);
    assert_eq!(&from_slice::<T>(bytes).expect("read"), v);
}

#[derive(BinIo, Debug, PartialEq)]
struct Unit;

#[derive(BinIo, Debug, PartialEq)]
struct Empty {}

#[derive(BinIo, Debug, PartialEq)]
struct EmptyTuple();

#[derive(BinIo, Debug, PartialEq)]
struct Pair(u8, i64);

#[derive(BinIo, Debug, PartialEq)]
pub struct Visible {
    /// documented
    pub(crate) a: u8,
    #[allow(dead_code)]
    pub r#type: Vec<(u8, u16)>,
    nested: Option<Vec<u8>>,
}

#[derive(BinIo, Debug, PartialEq)]
struct Wrap<T> {
    v: T,
}

#[derive(BinIo, Debug, PartialEq)]
struct Borrowed<'a, 'b, T> {
    venue: &'a str,
    symbol: &'b str,
    items: Vec<T>,
}

#[derive(BinIo, Debug, PartialEq)]
struct Sized_<const N: usize> {
    v: u8,
}

#[derive(BinIo, Debug, PartialEq)]
enum Tree {
    Leaf(i64),
    Node(Box<Tree>, Box<Tree>),
}

#[derive(BinIo, Debug, PartialEq)]
enum Shape {
    #[allow(dead_code)]
    Dot,
    Line {
        from: (i8, i8),
        to: (i8, i8),
    },
}

#[derive(BinIo, Debug, PartialEq)]
enum Coded {
    A = 3,
    B = 7,
}

#[derive(BinIo, Debug, PartialEq)]
enum Never {}

#[test]
fn unit_shapes_are_one_zero_byte() {
    same(&Unit, &[0]);
    same(&Empty {}, &[0]);
    same(&EmptyTuple(), &[0]);
    assert_eq!(from_slice::<Unit>(&[1]), Err(ReadError::UnitCode(1)));
}

#[test]
fn fields_in_declaration_order() {
    same(&Pair(1, -1), &[1, 0xff, 0xff]);
    same(
        &Visible {
            a: 5,
            r#type: vec![(1, 300)],
            nested: Some(vec![9]),
        },
        &[5, 1, 1, 0xfe, 0x2c, 0x01, 1, 1, 9],
    );
}

#[test]
fn generic_parameters() {
    same(&Wrap { v: 300u16 }, &[0xfe, 0x2c, 0x01]);
    same(
        &Wrap {
            v: Wrap { v: true },
        },
        &[1],
    );
    let b = Borrowed {
        venue: "IEX",
        symbol: "A",
        items: vec![1u8, 2],
    };
    same(&b, &[3, b'I', b'E', b'X', 1, b'A', 2, 1, 2]);
    same(&Sized_::<4> { v: 2 }, &[2]);
}

#[test]
fn enums_tag_by_declaration_order() {
    let t = Tree::Node(
        Box::new(Tree::Leaf(1)),
        Box::new(Tree::Node(Box::new(Tree::Leaf(2)), Box::new(Tree::Leaf(3)))),
    );
    same(&t, &[1, 0, 1, 1, 0, 2, 0, 3]);
    same(&Shape::Dot, &[0]);
    same(
        &Shape::Line {
            from: (0, 1),
            to: (-1, 2),
        },
        &[1, 0, 1, 0xff, 0xff, 2],
    );
    same(&Coded::A, &[0]);
    same(&Coded::B, &[1]);
    assert_eq!(
        from_slice::<Shape>(&[3]),
        Err(ReadError::SumTag {
            ty: "Shape",
            tag: 3
        })
    );
    assert_eq!(
        from_slice::<Never>(&[0]),
        Err(ReadError::EmptyType("Never"))
    );
}
