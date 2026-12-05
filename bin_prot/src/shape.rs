use std::fmt;

use crate::md5::Md5;
use crate::{ByteBuf, Bytes};

#[derive(Clone, Debug)]
pub enum Shape {
    Annotate(&'static str, Box<Shape>),
    Base(&'static str, Vec<Shape>),
    Tuple(Vec<Shape>),
    Record(Vec<(&'static str, Shape)>),
    Variant(Vec<(&'static str, Vec<Shape>)>),
    PolyVariant(Vec<(&'static str, Option<Shape>)>),
    Var(usize),
    Def {
        key: &'static str,
        args: Vec<Shape>,
        body: fn() -> Shape,
    },
}

pub trait BinShape {
    fn shape() -> Shape;
}

#[derive(Clone, Copy, Debug)]
pub struct Param<const I: usize>;

impl<const I: usize> BinShape for Param<I> {
    fn shape() -> Shape {
        Shape::Var(I)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Digest([u8; 16]);

impl Digest {
    pub fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }
}

impl fmt::Display for Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|b| write!(f, "{b:02x}"))
    }
}

impl fmt::Debug for Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

pub fn digest<T: BinShape + ?Sized>() -> Digest {
    Digest(Eval::default().eval(&[], &T::shape()))
}

type Md = [u8; 16];

fn md5(parts: &[&[u8]]) -> Md {
    let mut h = Md5::new();
    for p in parts {
        h.update(p);
    }
    h.finish()
}

fn string(s: &str) -> Md {
    md5(&[s.as_bytes()])
}

fn int(n: usize) -> Md {
    string(&n.to_string())
}

fn list(l: &[Md]) -> Md {
    let mut h = Md5::new();
    for d in l {
        h.update(d);
    }
    h.finish()
}

fn pair(a: &Md, b: &Md) -> Md {
    md5(&[a, b])
}

fn constructor(name: &str, l: &[Md]) -> Md {
    md5(&[name.as_bytes(), &list(l)])
}

#[derive(Debug, Default)]
struct Eval {
    defining: Vec<&'static str>,
}

impl Eval {
    fn all(&mut self, venv: &[Md], xs: &[Shape]) -> Vec<Md> {
        xs.iter().map(|x| self.eval(venv, x)).collect()
    }

    fn eval(&mut self, venv: &[Md], s: &Shape) -> Md {
        match s {
            // Inside its own definition a type refers to itself by a bare Rec_app.
            Shape::Annotate(_, x) if matches!(**x, Shape::Def { key, .. } if self.defining.contains(&key)) => {
                self.eval(venv, x)
            }
            Shape::Annotate(u, x) => {
                let x = self.eval(venv, x);
                constructor("annotate", &[string(u), x])
            }
            Shape::Base(u, xs) => {
                let xs = self.all(venv, xs);
                constructor("base", &[string(u), list(&xs)])
            }
            Shape::Tuple(xs) => {
                let xs = self.all(venv, xs);
                constructor("tuple", &[list(&xs)])
            }
            Shape::Record(fields) => {
                let fields: Vec<Md> = fields
                    .iter()
                    .map(|(name, x)| pair(&string(name), &self.eval(venv, x)))
                    .collect();
                constructor("record", &[list(&fields)])
            }
            Shape::Variant(cases) => {
                let cases: Vec<Md> = cases
                    .iter()
                    .map(|(name, xs)| pair(&string(name), &list(&self.all(venv, xs))))
                    .collect();
                constructor("variant", &[list(&cases)])
            }
            Shape::PolyVariant(cases) => {
                let mut cases: Vec<(&str, Md)> = cases
                    .iter()
                    .map(|(name, x)| {
                        let x = match x {
                            None => constructor("none", &[]),
                            Some(x) => constructor("some", &[self.eval(venv, x)]),
                        };
                        (*name, x)
                    })
                    .collect();
                cases.sort_by_key(|c| c.0);
                let cases: Vec<Md> = cases.iter().map(|(n, x)| pair(&string(n), x)).collect();
                constructor("poly_variant", &[list(&cases)])
            }
            Shape::Var(i) => venv[*i],
            Shape::Def { key, args, body } => {
                let args = self.all(venv, args);
                self.app(key, *body, &args)
            }
        }
    }

    fn app(&mut self, key: &'static str, body: fn() -> Shape, args: &[Md]) -> Md {
        if let Some(level) = self.defining.iter().position(|k| *k == key) {
            return constructor("rec_app", &[int(level), list(args)]);
        }
        let body = body();
        let vr = matches!(body, Shape::Record(_) | Shape::Variant(_));
        if !(vr && cyclic(key, &body, true) || cyclic(key, &body, false)) {
            return self.eval(args, &body);
        }
        let formals: Vec<Md> = (0..args.len())
            .map(|i| constructor("var", &[int(i)]))
            .collect();
        self.defining.push(key);
        let def = self.eval(&formals, &body);
        self.defining.pop();
        constructor("application", &[def, list(args)])
    }
}

fn cyclic(key: &str, body: &Shape, via_vr: bool) -> bool {
    let mut seen = Vec::new();
    walk(body, via_vr, &mut seen);
    seen.contains(&key)
}

fn walk(s: &Shape, via_vr: bool, seen: &mut Vec<&'static str>) {
    match s {
        Shape::Annotate(_, x) => walk(x, via_vr, seen),
        Shape::Base(_, xs) | Shape::Tuple(xs) => xs.iter().for_each(|x| walk(x, via_vr, seen)),
        Shape::Record(fields) if via_vr => fields.iter().for_each(|(_, x)| walk(x, via_vr, seen)),
        Shape::Variant(cases) if via_vr => cases
            .iter()
            .flat_map(|(_, xs)| xs)
            .for_each(|x| walk(x, via_vr, seen)),
        Shape::PolyVariant(cases) => {
            for x in cases.iter().filter_map(|c| c.1.as_ref()) {
                walk(x, via_vr, seen);
            }
        }
        Shape::Record(_) | Shape::Variant(_) | Shape::Var(_) => {}
        Shape::Def { key, args, body } => {
            if !seen.contains(key) {
                seen.push(key);
                walk(&body(), via_vr, seen);
            }
            for x in args {
                walk(x, via_vr, seen);
            }
        }
    }
}

macro_rules! base {
    ($($t:ty => $uuid:literal)*) => {$(
        impl BinShape for $t {
            fn shape() -> Shape {
                Shape::Base($uuid, Vec::new())
            }
        }
    )*};
}

base! {
    () => "unit"
    bool => "bool"
    i8 => "int"
    i16 => "int"
    u8 => "int"
    u16 => "int"
    u32 => "int"
    i32 => "int32"
    i64 => "int64"
    u64 => "u64"
    usize => "nat0"
    f64 => "float"
    str => "string"
    String => "string"
    Bytes<'_> => "bytes"
    ByteBuf => "bytes"
}

impl<T: BinShape> BinShape for Option<T> {
    fn shape() -> Shape {
        Shape::Base("option", vec![T::shape()])
    }
}

impl<T: BinShape> BinShape for [T] {
    fn shape() -> Shape {
        Shape::Base("array", vec![T::shape()])
    }
}

impl<T: BinShape> BinShape for Vec<T> {
    fn shape() -> Shape {
        <[T]>::shape()
    }
}

impl<T: BinShape + ?Sized> BinShape for Box<T> {
    fn shape() -> Shape {
        T::shape()
    }
}

impl<T: BinShape + ?Sized> BinShape for &T {
    fn shape() -> Shape {
        T::shape()
    }
}

macro_rules! tuples {
    ($(($($t:ident),+))*) => {$(
        impl<$($t: BinShape),+> BinShape for ($($t,)+) {
            fn shape() -> Shape {
                Shape::Tuple(vec![$($t::shape()),+])
            }
        }
    )*};
}

tuples! {
    (A, B)
    (A, B, C)
    (A, B, C, D)
    (A, B, C, D, E)
    (A, B, C, D, E, F)
}
