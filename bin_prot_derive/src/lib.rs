use std::fmt::Write;

use proc_macro::{Delimiter, Group, Ident, Spacing, TokenStream, TokenTree};

#[proc_macro_derive(BinIo, attributes(bin_prot))]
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
    Named(Vec<(String, String)>),
    Tuple(Vec<String>),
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
    annotate: Option<String>,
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

fn annotate(t: &[TokenTree]) -> Result<Option<String>, String> {
    let mut found = None;
    let mut i = 0;
    while is_punct(t.get(i), '#') {
        let Some(attr) = group(t.get(i + 1), Delimiter::Bracket) else {
            break;
        };
        i += 2;
        if ident(attr.first()).as_deref() != Some("bin_prot") {
            continue;
        }
        match group(attr.get(1), Delimiter::Parenthesis).as_deref() {
            Some(
                [
                    TokenTree::Ident(k),
                    TokenTree::Punct(eq),
                    TokenTree::Literal(v),
                ],
            ) if k.to_string() == "annotate"
                && eq.as_char() == '='
                && v.to_string().starts_with('"') =>
            {
                found = Some(v.to_string());
            }
            _ => return Err("expected #[bin_prot(annotate = \"...\")]".to_owned()),
        }
    }
    Ok(found)
}

fn shape_ty(t: &[TokenTree], params: &[Param]) -> TokenStream {
    let mut out = TokenStream::new();
    for (i, tt) in t.iter().enumerate() {
        let lifetime = i > 0 && is_punct(t.get(i - 1), '\'');
        out.extend([match tt {
            TokenTree::Group(g) => {
                let inner: Vec<TokenTree> = g.stream().into_iter().collect();
                let mut ng = Group::new(g.delimiter(), shape_ty(&inner, params));
                ng.set_span(g.span());
                TokenTree::Group(ng)
            }
            TokenTree::Ident(id) if lifetime => TokenTree::Ident(Ident::new("static", id.span())),
            TokenTree::Ident(id) => {
                let name = id.to_string();
                let index = params
                    .iter()
                    .filter_map(|p| match p {
                        Param::Type(n) => Some(n),
                        _ => None,
                    })
                    .position(|n| *n == name);
                if let Some(index) = index {
                    out.extend(
                        format!("::bin_prot::Param<{index}>")
                            .parse::<TokenStream>()
                            .expect("valid tokens"),
                    );
                    continue;
                }
                tt.clone()
            }
            _ => tt.clone(),
        }]);
    }
    out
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

fn parse_fields(t: Option<&TokenTree>, params: &[Param]) -> Result<Fields, String> {
    if let Some(body) = group(t, Delimiter::Brace) {
        let fields = split(&body, true)
            .into_iter()
            .map(|f| {
                let i = skip_attrs_and_vis(f, 0);
                let name = ident(f.get(i)).ok_or("expected a field name")?;
                if !is_punct(f.get(i + 1), ':') {
                    return Err("expected a field type");
                }
                Ok((name, shape_ty(&f[i + 2..], params).to_string()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        return Ok(Fields::Named(fields));
    }
    if let Some(body) = group(t, Delimiter::Parenthesis) {
        let tys = split(&body, true)
            .into_iter()
            .map(|f| shape_ty(&f[skip_attrs_and_vis(f, 0)..], params).to_string())
            .collect();
        return Ok(Fields::Tuple(tys));
    }
    Ok(Fields::Unit)
}

fn parse_variants(t: Option<&TokenTree>, params: &[Param]) -> Result<Vec<Variant>, String> {
    let body = group(t, Delimiter::Brace).ok_or("expected an enum body")?;
    split(&body, false)
        .into_iter()
        .map(|v| {
            let i = skip_attrs_and_vis(v, 0);
            let name = ident(v.get(i)).ok_or("expected a variant name")?;
            Ok(Variant {
                name,
                fields: parse_fields(v.get(i + 1), params)?,
            })
        })
        .collect()
}

fn parse(input: TokenStream) -> Result<Item, String> {
    let t: Vec<TokenTree> = input.into_iter().collect();
    let annotate = annotate(&t)?;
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
        "struct" => Body::Struct(parse_fields(t.get(i), &params)?),
        "enum" => Body::Enum(parse_variants(t.get(i), &params)?),
        "union" => return Err("unions have no wire format".to_owned()),
        _ => return Err("expected struct or enum".to_owned()),
    };
    if let Body::Enum(v) = &body
        && v.len() > 65536
    {
        return Err("more than 65536 variants".to_owned());
    }
    Ok(Item {
        name,
        annotate,
        params,
        body,
    })
}

fn bindings(fields: &Fields) -> Vec<String> {
    match fields {
        Fields::Unit => Vec::new(),
        Fields::Named(fields) => fields.iter().map(|f| f.0.clone()).collect(),
        Fields::Tuple(tys) => (0..tys.len()).map(|i| format!("__f{i}")).collect(),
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
        Fields::Named(fields) => {
            let f: Vec<String> = fields.iter().map(|f| format!("{}: {read}", f.0)).collect();
            format!("{path} {{ {} }}", f.join(", "))
        }
        Fields::Tuple(tys) => format!("{path}({})", vec![read; tys.len()].join(", ")),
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

fn shape_of(ty: &str) -> String {
    format!("<{ty} as ::bin_prot::BinShape>::shape()")
}

fn unraw(name: &str) -> &str {
    name.strip_prefix("r#").unwrap_or(name)
}

fn shape_fields(f: &Fields) -> String {
    match f {
        Fields::Unit => "::bin_prot::Shape::Base(\"unit\", ::std::vec::Vec::new())".to_owned(),
        Fields::Named(fields) if fields.is_empty() => shape_fields(&Fields::Unit),
        Fields::Named(fields) => {
            let f: Vec<String> = fields
                .iter()
                .map(|(n, ty)| format!("({:?}, {})", unraw(n), shape_of(ty)))
                .collect();
            format!("::bin_prot::Shape::Record(::std::vec![{}])", f.join(", "))
        }
        Fields::Tuple(tys) => match &tys[..] {
            [] => shape_fields(&Fields::Unit),
            [ty] => shape_of(ty),
            _ => {
                let t: Vec<String> = tys.iter().map(|ty| shape_of(ty)).collect();
                format!("::bin_prot::Shape::Tuple(::std::vec![{}])", t.join(", "))
            }
        },
    }
}

fn shape_variants(variants: &[Variant]) -> String {
    let cases: Vec<String> = variants
        .iter()
        .map(|v| {
            let args: Vec<String> = match &v.fields {
                Fields::Unit => Vec::new(),
                Fields::Named(_) => vec![shape_fields(&v.fields)],
                Fields::Tuple(tys) => tys.iter().map(|ty| shape_of(ty)).collect(),
            };
            format!("({:?}, ::std::vec![{}])", unraw(&v.name), args.join(", "))
        })
        .collect();
    format!(
        "::bin_prot::Shape::Variant(::std::vec![{}])",
        cases.join(", ")
    )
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
    let (mut shape_bounds, mut shape_args) = (String::new(), Vec::new());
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
                write!(shape_bounds, "{n}: ::bin_prot::BinShape, ").expect("String write");
                shape_args.push(shape_of(n));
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
    let body = match &item.body {
        Body::Struct(f) => shape_fields(f),
        Body::Enum(v) => shape_variants(v),
    };
    let mut shape = format!(
        "::bin_prot::Shape::Def {{ \
             key: ::core::concat!(::core::module_path!(), \"::{}\"), \
             args: ::std::vec![{}], \
             body: || {body}, \
         }}",
        unraw(&item.name),
        shape_args.join(", ")
    );
    if let Some(name) = &item.annotate {
        shape = format!("::bin_prot::Shape::Annotate({name}, ::std::boxed::Box::new({shape}))");
    }
    format!(
        "#[automatically_derived] \
         impl<{decls}> ::bin_prot::BinWrite for {ty} where {write_bounds} {{ \
             fn size(&self) -> usize {{ {size} }} \
             fn write(&self, __w: &mut ::bin_prot::Writer<'_>) -> ::core::result::Result<(), ::bin_prot::Full> {{ {write} }} \
         }} \
         #[automatically_derived] \
         impl<'__de, {decls}> ::bin_prot::BinRead<'__de> for {ty} where {read_bounds} {{ \
             fn read(__r: &mut ::bin_prot::Reader<'__de>) -> ::core::result::Result<Self, ::bin_prot::ReadError> {{ {read} }} \
         }} \
         #[automatically_derived] \
         impl<{decls}> ::bin_prot::BinShape for {ty} where {shape_bounds} {{ \
             fn shape() -> ::bin_prot::Shape {{ {shape} }} \
         }}"
    )
}
