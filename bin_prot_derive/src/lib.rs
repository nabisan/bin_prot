use std::fmt::Write;

use proc_macro::{Delimiter, Spacing, TokenStream, TokenTree};

#[proc_macro_derive(BinIo)]
pub fn bin_io(input: TokenStream) -> TokenStream {
    let code = match parse(input) {
        Ok(item) => expand(&item),
        Err(msg) => format!("::core::compile_error!({:?});", format!("bin_prot: {msg}")),
    };
    code.parse().expect("generated code is valid Rust")
}

enum Param {
    Lifetime(String),
    Type(String),
    Const { decl: String, name: String },
}

enum Fields {
    Unit,
    Named(Vec<String>),
    Tuple(usize),
}

struct Variant {
    name: String,
    fields: Fields,
}

enum Body {
    Struct(Fields),
    Enum(Vec<Variant>),
}

struct Item {
    name: String,
    params: Vec<Param>,
    body: Body,
}

fn is_punct(t: Option<&TokenTree>, c: char) -> bool {
    matches!(t, Some(TokenTree::Punct(p)) if p.as_char() == c)
}

fn ident(t: Option<&TokenTree>) -> Option<String> {
    match t {
        Some(TokenTree::Ident(i)) => Some(i.to_string()),
        _ => None,
    }
}

fn group(t: Option<&TokenTree>, d: Delimiter) -> Option<Vec<TokenTree>> {
    match t {
        Some(TokenTree::Group(g)) if g.delimiter() == d => Some(g.stream().into_iter().collect()),
        _ => None,
    }
}

fn skip_attrs_and_vis(t: &[TokenTree], mut i: usize) -> usize {
    loop {
        if is_punct(t.get(i), '#') && group(t.get(i + 1), Delimiter::Bracket).is_some() {
            i += 2;
        } else if ident(t.get(i)).as_deref() == Some("pub") {
            i += 1;
            if group(t.get(i), Delimiter::Parenthesis).is_some() {
                i += 1;
            }
        } else {
            return i;
        }
    }
}

fn split(t: &[TokenTree], angles: bool) -> Vec<&[TokenTree]> {
    let mut parts = Vec::new();
    let (mut depth, mut start) = (0i32, 0);
    for (i, tt) in t.iter().enumerate() {
        let TokenTree::Punct(p) = tt else { continue };
        let arrow = i > 0
            && matches!(&t[i - 1], TokenTree::Punct(q) if q.as_char() == '-' && q.spacing() == Spacing::Joint);
        match p.as_char() {
            '<' if angles => depth += 1,
            '>' if angles && !arrow => depth -= 1,
            ',' if depth == 0 => {
                parts.push(&t[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    if start < t.len() {
        parts.push(&t[start..]);
    }
    parts
}

fn parse_params(t: &[TokenTree]) -> Result<Vec<Param>, String> {
    split(t, true)
        .into_iter()
        .map(|p| match p {
            [TokenTree::Punct(q), TokenTree::Ident(i)] if q.as_char() == '\'' => {
                Ok(Param::Lifetime(format!("'{i}")))
            }
            [TokenTree::Ident(i)] => Ok(Param::Type(i.to_string())),
            [
                TokenTree::Ident(c),
                TokenTree::Ident(n),
                TokenTree::Punct(colon),
                ty @ ..,
            ] if c.to_string() == "const"
                && colon.as_char() == ':'
                && !ty.iter().any(|t| is_punct(Some(t), '=')) =>
            {
                let ty: Vec<String> = ty.iter().map(ToString::to_string).collect();
                Ok(Param::Const {
                    decl: format!("const {n}: {}", ty.join(" ")),
                    name: n.to_string(),
                })
            }
            _ => Err("bounds and defaults on generic parameters are not supported".to_owned()),
        })
        .collect()
}

fn parse_fields(t: Option<&TokenTree>) -> Result<Fields, String> {
    if let Some(body) = group(t, Delimiter::Brace) {
        let names = split(&body, true)
            .into_iter()
            .map(|f| ident(f.get(skip_attrs_and_vis(f, 0))).ok_or("expected a field name"))
            .collect::<Result<Vec<_>, _>>()?;
        return Ok(Fields::Named(names));
    }
    if let Some(body) = group(t, Delimiter::Parenthesis) {
        return Ok(Fields::Tuple(split(&body, true).len()));
    }
    Ok(Fields::Unit)
}

fn parse_variants(t: Option<&TokenTree>) -> Result<Vec<Variant>, String> {
    let body = group(t, Delimiter::Brace).ok_or("expected an enum body")?;
    split(&body, false)
        .into_iter()
        .map(|v| {
            let i = skip_attrs_and_vis(v, 0);
            let name = ident(v.get(i)).ok_or("expected a variant name")?;
            Ok(Variant {
                name,
                fields: parse_fields(v.get(i + 1))?,
            })
        })
        .collect()
}

fn parse(input: TokenStream) -> Result<Item, String> {
    let t: Vec<TokenTree> = input.into_iter().collect();
    let mut i = skip_attrs_and_vis(&t, 0);
    let kind = ident(t.get(i)).ok_or("expected struct or enum")?;
    let name = ident(t.get(i + 1)).ok_or("expected a type name")?;
    i += 2;
    let mut params = Vec::new();
    if is_punct(t.get(i), '<') {
        let mut depth = 0;
        let end = t[i..]
            .iter()
            .position(|tt| {
                depth += i32::from(is_punct(Some(tt), '<')) - i32::from(is_punct(Some(tt), '>'));
                depth == 0
            })
            .ok_or("unclosed generics")?;
        params = parse_params(&t[i + 1..i + end])?;
        i += end + 1;
    }
    if ident(t.get(i)).as_deref() == Some("where") {
        return Err("where clauses are not supported".to_owned());
    }
    let body = match kind.as_str() {
        "struct" => Body::Struct(parse_fields(t.get(i))?),
        "enum" => Body::Enum(parse_variants(t.get(i))?),
        "union" => return Err("unions have no wire format".to_owned()),
        _ => return Err("expected struct or enum".to_owned()),
    };
    if let Body::Enum(v) = &body
        && v.len() > 65536
    {
        return Err("more than 65536 variants".to_owned());
    }
    Ok(Item { name, params, body })
}

fn bindings(fields: &Fields) -> Vec<String> {
    match fields {
        Fields::Unit => Vec::new(),
        Fields::Named(names) => names.clone(),
        Fields::Tuple(n) => (0..*n).map(|i| format!("__f{i}")).collect(),
    }
}

fn pattern(path: &str, fields: &Fields) -> String {
    let b = bindings(fields).join(", ");
    match fields {
        Fields::Unit => path.to_owned(),
        Fields::Named(_) => format!("{path} {{ {b} }}"),
        Fields::Tuple(_) => format!("{path}({b})"),
    }
}

fn construct(path: &str, fields: &Fields) -> String {
    let read = "::bin_prot::BinRead::read(__r)?";
    match fields {
        Fields::Unit => path.to_owned(),
        Fields::Named(names) => {
            let f: Vec<String> = names.iter().map(|n| format!("{n}: {read}")).collect();
            format!("{path} {{ {} }}", f.join(", "))
        }
        Fields::Tuple(n) => format!("{path}({})", vec![read; *n].join(", ")),
    }
}

fn size_sum(fields: &Fields, base: usize) -> String {
    let mut s = base.to_string();
    for b in bindings(fields) {
        write!(s, " + ::bin_prot::BinWrite::size({b})").expect("String write");
    }
    s
}

fn write_fields(fields: &Fields) -> String {
    let mut s = String::new();
    for b in bindings(fields) {
        write!(s, "::bin_prot::BinWrite::write({b}, __w)?; ").expect("String write");
    }
    s
}

struct Code {
    size: String,
    write: String,
    read: String,
}

fn struct_code(f: &Fields) -> Code {
    if bindings(f).is_empty() {
        return Code {
            size: "1".to_owned(),
            write: "__w.u8(0)".to_owned(),
            read: format!(
                "<() as ::bin_prot::BinRead>::read(__r)?; Ok({})",
                construct("Self", f)
            ),
        };
    }
    let pat = pattern("Self", f);
    Code {
        size: format!("let {pat} = self; {}", size_sum(f, 0)),
        write: format!("let {pat} = self; {}Ok(())", write_fields(f)),
        read: format!("Ok({})", construct("Self", f)),
    }
}

fn enum_code(name: &str, variants: &[Variant]) -> Code {
    if variants.is_empty() {
        return Code {
            size: "match *self {}".to_owned(),
            write: "match *self {}".to_owned(),
            read: format!("Err(::bin_prot::ReadError::EmptyType({name:?}))"),
        };
    }
    let wide = variants.len() > 256;
    let (mut size, mut write, mut read) = (String::new(), String::new(), String::new());
    for (tag, v) in variants.iter().enumerate() {
        let path = format!("Self::{}", v.name);
        let pat = pattern(&path, &v.fields);
        let (tag_size, tag_write) = if wide {
            (2, format!("__w.bytes(&{tag}u16.to_le_bytes())?; "))
        } else {
            (1, format!("__w.u8({tag})?; "))
        };
        let fields = write_fields(&v.fields);
        write!(size, "{pat} => {}, ", size_sum(&v.fields, tag_size)).expect("String write");
        write!(write, "{pat} => {{ {tag_write}{fields}Ok(()) }} ").expect("String write");
        write!(read, "{tag} => Ok({}), ", construct(&path, &v.fields)).expect("String write");
    }
    let tag = if wide {
        "u16::from_le_bytes([__r.u8()?, __r.u8()?])"
    } else {
        "u16::from(__r.u8()?)"
    };
    Code {
        size: format!("match self {{ {size} }}"),
        write: format!("match self {{ {write} }}"),
        read: format!(
            "match {tag} {{ {read}tag => Err(::bin_prot::ReadError::SumTag {{ ty: {name:?}, tag }}) }}"
        ),
    }
}

fn expand(item: &Item) -> String {
    let (mut decls, mut args) = (Vec::new(), Vec::new());
    let (mut write_bounds, mut read_bounds) = (String::new(), String::new());
    for p in &item.params {
        match p {
            Param::Lifetime(n) => {
                decls.push(n.as_str());
                args.push(n.as_str());
                write!(read_bounds, "'__de: {n}, ").expect("String write");
            }
            Param::Type(n) => {
                decls.push(n.as_str());
                args.push(n.as_str());
                write!(write_bounds, "{n}: ::bin_prot::BinWrite, ").expect("String write");
                write!(read_bounds, "{n}: ::bin_prot::BinRead<'__de>, ").expect("String write");
            }
            Param::Const { decl, name } => {
                decls.push(decl.as_str());
                args.push(name.as_str());
            }
        }
    }
    let decls = decls.join(", ");
    let ty = format!("{}<{}>", item.name, args.join(", "));
    let Code { size, write, read } = match &item.body {
        Body::Struct(f) => struct_code(f),
        Body::Enum(v) => enum_code(&item.name, v),
    };
    format!(
        "#[automatically_derived] \
         impl<{decls}> ::bin_prot::BinWrite for {ty} where {write_bounds} {{ \
             fn size(&self) -> usize {{ {size} }} \
             fn write(&self, __w: &mut ::bin_prot::Writer<'_>) -> ::core::result::Result<(), ::bin_prot::Full> {{ {write} }} \
         }} \
         #[automatically_derived] \
         impl<'__de, {decls}> ::bin_prot::BinRead<'__de> for {ty} where {read_bounds} {{ \
             fn read(__r: &mut ::bin_prot::Reader<'__de>) -> ::core::result::Result<Self, ::bin_prot::ReadError> {{ {read} }} \
         }}"
    )
}
