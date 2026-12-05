use std::collections::HashMap;
use std::fmt::Debug;

use bin_prot::{
    BinIo, BinRead, BinShape, BinWrite, ByteBuf, Bytes, Shape, digest, frame, from_slice, to_vec,
};

#[derive(BinIo, Debug, PartialEq)]
enum Side {
    Buy,
    Sell,
}

#[derive(BinIo, Debug, PartialEq)]
struct Fill<'a> {
    px: i64,
    qty: i64,
    side: Side,
    venue: &'a str,
}

#[derive(BinIo, Debug, PartialEq)]
enum Event {
    Fill(i64, String),
    Cancel { id: i64 },
    Heartbeat,
}

macro_rules! wide {
    ($($v:ident)*) => {
        #[derive(BinIo, Debug, PartialEq)]
        enum Wide { $($v),* }
    };
}

wide! {
    V0 V1 V2 V3 V4 V5 V6 V7 V8 V9 V10 V11 V12 V13 V14 V15 V16 V17 V18 V19
    V20 V21 V22 V23 V24 V25 V26 V27 V28 V29 V30 V31 V32 V33 V34 V35 V36 V37 V38 V39
    V40 V41 V42 V43 V44 V45 V46 V47 V48 V49 V50 V51 V52 V53 V54 V55 V56 V57 V58 V59
    V60 V61 V62 V63 V64 V65 V66 V67 V68 V69 V70 V71 V72 V73 V74 V75 V76 V77 V78 V79
    V80 V81 V82 V83 V84 V85 V86 V87 V88 V89 V90 V91 V92 V93 V94 V95 V96 V97 V98 V99
    V100 V101 V102 V103 V104 V105 V106 V107 V108 V109 V110 V111 V112 V113 V114 V115 V116 V117 V118 V119
    V120 V121 V122 V123 V124 V125 V126 V127 V128 V129 V130 V131 V132 V133 V134 V135 V136 V137 V138 V139
    V140 V141 V142 V143 V144 V145 V146 V147 V148 V149 V150 V151 V152 V153 V154 V155 V156 V157 V158 V159
    V160 V161 V162 V163 V164 V165 V166 V167 V168 V169 V170 V171 V172 V173 V174 V175 V176 V177 V178 V179
    V180 V181 V182 V183 V184 V185 V186 V187 V188 V189 V190 V191 V192 V193 V194 V195 V196 V197 V198 V199
    V200 V201 V202 V203 V204 V205 V206 V207 V208 V209 V210 V211 V212 V213 V214 V215 V216 V217 V218 V219
    V220 V221 V222 V223 V224 V225 V226 V227 V228 V229 V230 V231 V232 V233 V234 V235 V236 V237 V238 V239
    V240 V241 V242 V243 V244 V245 V246 V247 V248 V249 V250 V251 V252 V253 V254 V255 V256 V257 V258 V259
    V260 V261 V262 V263 V264 V265 V266 V267 V268 V269 V270 V271 V272 V273 V274 V275 V276 V277 V278 V279
    V280 V281 V282 V283 V284 V285 V286 V287 V288 V289 V290 V291 V292 V293 V294 V295 V296 V297 V298 V299
}

#[derive(BinIo)]
struct Pair(i64, String);

#[derive(BinIo)]
struct Quote<T> {
    q: T,
}

#[derive(BinIo)]
struct Holder {
    a: Quote<i64>,
    b: Quote<String>,
}

#[derive(BinIo)]
enum Tree {
    Leaf(i64),
    Node(Box<Tree>, Box<Tree>),
}

#[derive(BinIo)]
enum BTree<T> {
    BLeaf(T),
    BNode(Box<BTree<T>>, Box<BTree<T>>),
}

#[derive(BinIo)]
enum Ping {
    Ping(Option<Box<Pong>>),
}

#[derive(BinIo)]
enum Pong {
    Pong(Vec<Ping>),
}

#[derive(BinIo)]
struct Id(i64);

#[derive(BinIo)]
#[bin_prot(annotate = "px")]
struct Px(i64);

#[derive(BinIo)]
#[bin_prot(annotate = "atree")]
enum ATree {
    ALeaf,
    ANode(Box<ATree>, Box<ATree>),
}

#[derive(BinIo)]
struct Wrapped(i64, Box<WNode>);

#[derive(BinIo)]
enum WNode {
    WLeaf,
    WNode(Wrapped),
}

#[derive(BinIo)]
struct RList {
    head: i64,
    tail: Option<Box<RList>>,
}

#[derive(BinIo)]
struct Forest {
    left: Tree,
    right: Tree,
}

#[derive(BinIo)]
struct Wr(i64, Box<WRec>);

#[derive(BinIo)]
struct WRec {
    w: Option<Wr>,
}

#[derive(BinIo)]
enum QTree {
    QLeaf,
    QNode(Quote<Box<QTree>>),
}

#[derive(BinIo)]
struct Nest(Vec<Nest>);

#[derive(BinIo)]
enum Never {}

struct Pv;

impl BinShape for Pv {
    fn shape() -> Shape {
        Shape::PolyVariant(vec![("B", Some(u8::shape())), ("A", None)])
    }
}

struct Pr;

impl BinShape for Pr {
    fn shape() -> Shape {
        Shape::Def {
            key: concat!(module_path!(), "::Pr"),
            args: Vec::new(),
            body: || Shape::PolyVariant(vec![("Leaf", None), ("Node", Some(<(Pr, Pr)>::shape()))]),
        }
    }
}

fn golden() -> HashMap<&'static str, Vec<u8>> {
    include_str!("golden.txt")
        .lines()
        .map(|line| {
            let (name, hex) = line.rsplit_once(' ').expect("name hex");
            let bytes = (0..hex.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("hex"))
                .collect();
            (name, bytes)
        })
        .collect()
}

fn check<'a, T>(golden: &'a HashMap<&str, Vec<u8>>, name: &str, v: &T)
where
    T: BinWrite + BinRead<'a> + PartialEq + Debug,
{
    let want = golden
        .get(name)
        .unwrap_or_else(|| panic!("no golden case {name}"));
    assert_eq!(&to_vec(v), want, "{name} write");
    assert_eq!(v.size(), want.len(), "{name} size");
    assert_eq!(&from_slice::<T>(want).expect(name), v, "{name} read");
}

#[test]
fn ints() {
    let g = golden();
    let ints = [
        0,
        1,
        127,
        128,
        255,
        256,
        32767,
        32768,
        65535,
        65536,
        2_147_483_647,
        2_147_483_648,
        -1,
        -128,
        -129,
        -32768,
        -32769,
        -2_147_483_648,
        -2_147_483_649,
        i64::MIN,
        i64::MAX,
    ];
    for n in ints {
        let name = format!("int64 {n}");
        check(&g, &name, &n);
        if let Ok(n) = i32::try_from(n) {
            check(&g, &name, &n);
        }
        if let Ok(n) = u8::try_from(n) {
            check(&g, &name, &n);
        }
        if let Ok(n) = i16::try_from(n) {
            check(&g, &name, &n);
        }
        check(&g, &name, &n.cast_unsigned());
    }
    for n in [0usize, 127, 128, 65535, 65536, 4_294_967_295, 4_294_967_296] {
        check(&g, &format!("nat0 {n}"), &n);
    }
}

#[test]
fn floats() {
    let g = golden();
    let cases = [
        ("float 0", 0u64),
        ("float -0", 0x8000_0000_0000_0000),
        ("float 1.5", 0x3ff8_0000_0000_0000),
        ("float inf", 0x7ff0_0000_0000_0000),
        ("float -inf", 0xfff0_0000_0000_0000),
    ];
    for (name, bits) in cases {
        check(&g, name, &f64::from_bits(bits));
    }
    let nan = f64::from_bits(0x7ff8_0000_0000_0000);
    assert_eq!(&to_vec(&nan), &g["float nan"]);
    assert_eq!(
        from_slice::<f64>(&g["float nan"]).map(f64::to_bits),
        Ok(nan.to_bits())
    );
}

#[test]
fn scalars_and_containers() {
    let g = golden();
    check(&g, "bool false", &false);
    check(&g, "bool true", &true);
    check(&g, "unit", &());
    check(&g, "string empty", &"");
    check(&g, "string IEX", &"IEX");
    check(&g, "string IEX", &"IEX".to_owned());
    check(&g, "string 200", &"x".repeat(200));
    check(&g, "bytes 00ff", &Bytes(&[0x00, 0xff]));
    check(&g, "option none", &None::<i64>);
    check(&g, "option some 5", &Some(5i64));
    check(&g, "list empty", &Vec::<i64>::new());
    check(&g, "list 1 2 300", &vec![1i64, 2, 300]);
    check(&g, "array 1 2 300", &vec![1i64, 2, 300]);
    check(&g, "pair", &(-7i64, "BTC"));
}

#[test]
fn derived() {
    let g = golden();
    let fill = Fill {
        px: 101_250_000_000,
        qty: 3,
        side: Side::Sell,
        venue: "IEX",
    };
    check(&g, "fill", &fill);
    check(&g, "event fill", &Event::Fill(42, "XOM".to_owned()));
    check(&g, "event cancel", &Event::Cancel { id: 300 });
    check(&g, "event heartbeat", &Event::Heartbeat);
    check(&g, "wide 0", &Wide::V0);
    check(&g, "wide 255", &Wide::V255);
    check(&g, "wide 256", &Wide::V256);
    check(&g, "wide 299", &Wide::V299);

    let mut out = Vec::new();
    frame::write(&fill, &mut out);
    assert_eq!(out, g["frame fill"]);
}

fn shape<T: BinShape + ?Sized>(g: &HashMap<&str, Vec<u8>>, name: &str) {
    let want = &g[format!("shape {name}").as_str()];
    assert_eq!(digest::<T>().as_bytes(), &want[..], "{name}");
}

#[test]
fn shapes() {
    let g = golden();
    shape::<()>(&g, "unit");
    shape::<bool>(&g, "bool");
    shape::<i8>(&g, "int");
    shape::<i16>(&g, "int");
    shape::<u8>(&g, "int");
    shape::<u16>(&g, "int");
    shape::<u32>(&g, "int");
    shape::<i32>(&g, "int32");
    shape::<i64>(&g, "int64");
    shape::<usize>(&g, "nat0");
    shape::<f64>(&g, "float");
    shape::<str>(&g, "string");
    shape::<String>(&g, "string");
    shape::<&str>(&g, "string");
    shape::<ByteBuf>(&g, "bytes");
    shape::<Bytes<'_>>(&g, "bytes");
    shape::<Option<i64>>(&g, "option");
    shape::<Vec<i64>>(&g, "array");
    shape::<[i64]>(&g, "array");
    shape::<(i64, String)>(&g, "pair");
    shape::<Pair>(&g, "pair");
    shape::<Side>(&g, "side");
    shape::<Fill<'_>>(&g, "fill");
    shape::<Event>(&g, "event");
    shape::<Quote<String>>(&g, "quote");
    shape::<Holder>(&g, "holder");
    shape::<Tree>(&g, "tree");
    shape::<BTree<String>>(&g, "btree");
    shape::<Ping>(&g, "ping");
    shape::<Id>(&g, "id");
    shape::<Box<Id>>(&g, "int64");
    shape::<Px>(&g, "px");
    shape::<ATree>(&g, "atree");
    shape::<Wrapped>(&g, "wrapped");
    shape::<RList>(&g, "rlist");
    shape::<Forest>(&g, "forest");
    shape::<Wr>(&g, "wr");
    shape::<QTree>(&g, "qtree");
    shape::<Nest>(&g, "nest");
    shape::<Pv>(&g, "pv");
    shape::<Pr>(&g, "pr");
    shape::<Never>(&g, "never");
}
