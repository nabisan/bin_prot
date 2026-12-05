use std::fs::File;
use std::hint::black_box;
use std::io::{BufReader, Write};
use std::time::Instant;

use bin_prot::{BinIo, BinWrite, Writer, frame, from_slice, to_vec};

#[derive(BinIo, Debug)]
enum Side {
    Buy,
    Sell,
}

#[derive(BinIo, Debug)]
struct Fill<'a> {
    ts: i64,
    px: i64,
    qty: i64,
    side: Side,
    venue: &'a str,
    order: u64,
}

fn report(name: &str, calls: u32, mut call: impl FnMut(u32)) {
    let start = Instant::now();
    for i in 0..calls {
        call(black_box(i));
    }
    let tenths = start.elapsed().as_nanos() * 10 / u128::from(calls);
    println!("{name:<28} {:>7}.{} ns/call", tenths / 10, tenths % 10);
}

fn fill(i: u32) -> Fill<'static> {
    Fill {
        ts: 1_764_900_000_000_000_000 + i64::from(i),
        px: 101_250_000_000 + i64::from(i % 1000),
        qty: 100,
        side: if i.is_multiple_of(2) {
            Side::Buy
        } else {
            Side::Sell
        },
        venue: "IEX",
        order: u64::from(i),
    }
}

fn main() {
    const CALLS: u32 = 5_000_000;
    const FRAMES: u32 = 1_000_000;
    let mut buf = [0u8; 64];
    report("write Fill", CALLS, |i| {
        let f = fill(i);
        let mut w = Writer::new(&mut buf);
        f.write(&mut w).expect("fits");
        black_box(w.pos());
    });
    let bytes = to_vec(&fill(7));
    report("read Fill (borrowed str)", CALLS, |_| {
        black_box(from_slice::<Fill<'_>>(black_box(&bytes)).ok());
    });

    let v: Vec<i64> = (0..1000).map(|i| i * 7919 - 3_000_000).collect();
    let mut out = vec![0u8; v.size()];
    report("write Vec<i64> x1000", 20_000, |_| {
        black_box(&v)
            .write(&mut Writer::new(&mut out))
            .expect("fits");
    });
    report("read Vec<i64> x1000", 20_000, |_| {
        black_box(from_slice::<Vec<i64>>(black_box(&out)).ok());
    });

    let path = std::env::temp_dir().join("bin_prot_bench.frames");
    let mut file_bytes = Vec::new();
    for i in 0..FRAMES {
        frame::write(&fill(i), &mut file_bytes);
    }
    File::create(&path)
        .and_then(|mut f| f.write_all(&file_bytes))
        .expect("write bench file");
    let mut r = BufReader::new(File::open(&path).expect("open"));
    let mut frame_buf = Vec::new();
    let start = Instant::now();
    let mut n = 0u32;
    while let Some(p) = frame::read_from(&mut r, &mut frame_buf, 1024).expect("frame") {
        black_box(from_slice::<Fill<'_>>(p).expect("fill"));
        n += 1;
    }
    let tenths = start.elapsed().as_nanos() * 10 / u128::from(n);
    println!(
        "{:<28} {:>7}.{} ns/call",
        "frame read + decode (file)",
        tenths / 10,
        tenths % 10
    );
    std::fs::remove_file(&path).expect("remove bench file");
}
