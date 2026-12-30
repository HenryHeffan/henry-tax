//! `params!`, which reads yearly numbers from JSON files while compiling.

use std::path::Path;

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::parse::{ParseStream, Parser};
use syn::{Attribute, Error, Ident, LitInt, LitStr, Result, Token, braced};

use crate::json::{self, Table, Value};
use crate::parse::{Name, Notes, check_name, type_name};

struct Param {
    notes: Notes,
    name: Ident,
    kind: Kind,
    /// The choice it differs by.
    by: Option<syn::Path>,
    first: u16,
    last: u16,
}

#[derive(Clone, Copy)]
enum Kind {
    Money,
    Rate,
    Count,
    Brackets,
    Schedule,
}

struct Params {
    namespace: String,
    folder: LitStr,
    first: u16,
    last: u16,
    params: Vec<Param>,
}

fn word(input: ParseStream, expected: &str) -> Result<()> {
    let word = input.parse::<Ident>()?;
    if word == expected {
        return Ok(());
    }
    Err(Error::new(word.span(), format!("expected `{expected}`")))
}

fn parse(input: ParseStream) -> Result<Params> {
    let namespace = input.parse::<Name>()?.text();
    input.parse::<Token![,]>()?;
    word(input, "from")?;
    input.parse::<Token![=]>()?;
    let folder = input.parse::<LitStr>()?;
    input.parse::<Token![,]>()?;
    word(input, "years")?;
    input.parse::<Token![=]>()?;
    // Both ends are given, so that a year whose file is missing stops the build.
    let first = input.parse::<LitInt>()?.base10_parse::<u16>()?;
    input.parse::<Token![..=]>()?;
    let last = input.parse::<LitInt>()?.base10_parse::<u16>()?;

    let content;
    braced!(content in input);
    let mut params: Vec<Param> = Vec::new();
    while !content.is_empty() {
        let attributes = content.call(Attribute::parse_outer)?;
        let name = content.parse::<Ident>()?;
        check_name(&name)?;
        if params.iter().any(|param| param.name == name) {
            return Err(Error::new(
                name.span(),
                format!("`{name}` is declared twice"),
            ));
        }
        content.parse::<Token![:]>()?;
        let kind = content.parse::<Ident>()?;
        let kind = match kind.to_string().as_str() {
            "Money" => Kind::Money,
            "Rate" => Kind::Rate,
            "u32" => Kind::Count,
            "Brackets" => Kind::Brackets,
            "Schedule" => Kind::Schedule,
            _ => {
                let message = "a yearly number is Money, Rate, u32, Brackets or Schedule";
                return Err(Error::new(kind.span(), message));
            }
        };
        let by = if content.peek(Ident) {
            word(&content, "by")?;
            Some(content.parse()?)
        } else {
            None
        };
        let (mut from, mut until) = (first, last);
        if content.peek(Token![in]) {
            content.parse::<Token![in]>()?;
            from = content.parse::<LitInt>()?.base10_parse::<u16>()?;
            if content.peek(Token![..=]) {
                content.parse::<Token![..=]>()?;
                until = content.parse::<LitInt>()?.base10_parse::<u16>()?;
            } else {
                content.parse::<Token![..]>()?;
            }
        }
        params.push(Param {
            notes: Notes::read(&attributes, &name)?,
            name,
            kind,
            by,
            first: first.max(from),
            last: last.min(until),
        });
        if !content.is_empty() {
            content.parse::<Token![,]>()?;
        }
    }
    Ok(Params {
        namespace,
        folder,
        first,
        last,
        params,
    })
}

#[expect(
    clippy::disallowed_methods,
    reason = "this runs while compiling. Rules still can't read files"
)]
pub fn params(input: TokenStream) -> Result<TokenStream> {
    let root = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    expand(input, |file| {
        std::fs::read_to_string(Path::new(&root).join(file)).map_err(|error| error.to_string())
    })
}

fn expand(
    input: TokenStream,
    read: impl Fn(&str) -> std::result::Result<String, String>,
) -> Result<TokenStream> {
    let input = parse.parse2(input)?;
    let folder = input.folder.value();
    let mut files = Vec::new();
    let mut tracked = TokenStream::new();
    for year in input.first..=input.last {
        let file = format!("{folder}/{year}.json");
        let fail = |error: String| Error::new(input.folder.span(), format!("{file}: {error}"));
        let table = read(&file).map_err(fail)?;
        let table = json::table(&table).map_err(|error| fail(error.to_string()))?;
        files.push((year, file.clone(), table));
        // Makes cargo build again when the file changes.
        tracked.extend(quote! {
            const _: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/", #file));
        });
    }

    let mut output = tracked;
    let mut types = Vec::new();
    for param in &input.params {
        output.extend(param.write(&input.namespace, &files)?);
        types.push(type_name(&param.name));
    }
    Ok(quote! {
        #output

        /// Every yearly number declared here.
        pub const PARAMS: &[crate::engine::ParamInfo] =
            &[#(<#types as crate::engine::Parameter>::INFO),*];
    })
}

impl Param {
    fn write(&self, namespace: &str, files: &[(u16, String, Table)]) -> Result<TokenStream> {
        let (name, ty, about) = (&self.name, type_name(&self.name), &self.notes.about);
        let rust = self.kind.rust();
        let mut sources = Vec::new();
        let mut years = Vec::new();
        for (year, file, table) in files {
            if !(self.first..=self.last).contains(year) {
                if json::find(table, &name.to_string()).is_some() {
                    let message = format!("{file} has `{name}`, but it isn't declared for {year}");
                    return Err(Error::new(name.span(), message));
                }
                continue;
            }
            let (source, value) = self
                .value(table)
                .map_err(|error| Error::new(name.span(), format!("{file}: `{name}` {error}")))?;
            sources.push(quote!((#year, #source)));
            years.push(quote! {
                #year => {
                    let value: Self::Value = #value;
                    Some(value)
                }
            });
        }
        if years.is_empty() {
            return Err(Error::new(
                name.span(),
                format!("`{name}` covers none of these years"),
            ));
        }
        let value = match &self.by {
            Some(by) => quote!(fn(#by) -> #rust),
            None => rust,
        };
        let key = format!("{namespace}.{name}");
        Ok(quote! {
            #[doc = #about]
            #[derive(Clone, Copy, Debug)]
            pub struct #ty;

            impl crate::engine::Parameter for #ty {
                type Value = #value;
                const INFO: crate::engine::ParamInfo = crate::engine::ParamInfo {
                    key: crate::engine::FactKey::declared(#key),
                    about: #about,
                    sources: &[#(#sources),*],
                };

                fn for_year(year: u16) -> Option<Self::Value> {
                    match year {
                        #(#years)*
                        _ => None,
                    }
                }
            }
        })
    }

    /// The source and the value in one year's file.
    fn value(&self, file: &Table) -> std::result::Result<(String, TokenStream), String> {
        let table = match json::find(file, &self.name.to_string()) {
            Some(Value::Table(table)) => table,
            Some(_) => return Err("must be an object, with a `source`".into()),
            None => return Err("is missing".into()),
        };
        let source = match json::find(table, "source") {
            Some(Value::Text(source)) if !source.trim().is_empty() => source.clone(),
            _ => return Err("needs a `source`".into()),
        };
        if let Some(note) = json::find(table, "note")
            && !matches!(note, Value::Text(_))
        {
            return Err("has a `note` that isn't text".into());
        }
        let mut numbers = table
            .iter()
            .filter(|(key, _)| key != "source" && key != "note");
        let Some(by) = &self.by else {
            return match (numbers.next(), numbers.next()) {
                (Some((key, value)), None) if key == "value" => {
                    Ok((source, self.kind.read(value)?))
                }
                _ => Err("needs `source` and `value`, and nothing else".into()),
            };
        };
        // If a status is missing here, the compiler says which.
        let mut arms = TokenStream::new();
        for (key, value) in numbers {
            let option = Ident::new(key, Span::call_site());
            let option = Ident::new(&type_name(&option).to_string(), self.name.span());
            let value = self
                .kind
                .read(value)
                .map_err(|error| format!("has a problem in `{key}`: it {error}"))?;
            arms.extend(quote!(#by::#option => #value,));
        }
        Ok((source, quote!(|by| match by { #arms })))
    }
}

impl Kind {
    fn rust(self) -> TokenStream {
        match self {
            Self::Money => quote!(crate::engine::Money),
            Self::Rate => quote!(crate::engine::Rate),
            Self::Count => quote!(u32),
            Self::Brackets => quote!(crate::engine::Brackets),
            Self::Schedule => quote!(crate::engine::Schedule),
        }
    }

    fn read(self, value: &Value) -> std::result::Result<TokenStream, String> {
        match self {
            Self::Money => {
                let cents = decimal(value, 2)?;
                Ok(quote!(crate::engine::Money::cents(#cents)))
            }
            Self::Rate => {
                let billionths = decimal(value, 9)?;
                Ok(quote!(crate::engine::Rate::billionths(#billionths)))
            }
            Self::Count => {
                let Value::Whole(count) = value else {
                    return Err("must be a whole number".into());
                };
                let count = u32::try_from(*count).map_err(|_| "must be a whole number")?;
                Ok(quote!(#count))
            }
            Self::Brackets => brackets(value),
            Self::Schedule => schedule(value),
        }
    }
}

/// `[[0, "0.10"], [11600, "0.12"]]`: where each slice starts, and its rate.
fn brackets(value: &Value) -> std::result::Result<TokenStream, String> {
    let shape = "must be a list like [[0, \"0.10\"], [11600, \"0.12\"]]";
    let mut slices = TokenStream::new();
    for [over, rate] in rows(value, shape)? {
        let (over, rate) = (decimal(over, 2)?, decimal(rate, 9)?);
        slices.extend(quote! {
            (crate::engine::Money::cents(#over), crate::engine::Rate::billionths(#rate)),
        });
    }
    Ok(quote!({
        const SLICES: &[(crate::engine::Money, crate::engine::Rate)] = &[#slices];
        crate::engine::Brackets::new(SLICES)
    }))
}

/// `[[0, 0, "0.04"], [8500, 340, "0.045"]]`: where each row starts, its amount, and its rate.
fn schedule(value: &Value) -> std::result::Result<TokenStream, String> {
    let shape = "must be a list like [[0, 0, \"0.04\"], [8500, 340, \"0.045\"]]";
    let mut printed = TokenStream::new();
    for [over, base, rate] in rows(value, shape)? {
        let (over, base, rate) = (decimal(over, 2)?, decimal(base, 2)?, decimal(rate, 9)?);
        printed.extend(quote! {(
            crate::engine::Money::cents(#over),
            crate::engine::Money::cents(#base),
            crate::engine::Rate::billionths(#rate),
        ),});
    }
    Ok(quote!({
        const ROWS: &[(crate::engine::Money, crate::engine::Money, crate::engine::Rate)] =
            &[#printed];
        crate::engine::Schedule::new(ROWS)
    }))
}

/// Rows of numbers. The first number in each says where it starts, from zero and going up.
fn rows<'a, const N: usize>(
    value: &'a Value,
    shape: &str,
) -> std::result::Result<Vec<&'a [Value; N]>, String> {
    let Value::List(list) = value else {
        return Err(shape.into());
    };
    let mut rows = Vec::new();
    let mut before = None;
    for row in list {
        let Value::List(row) = row else {
            return Err(shape.into());
        };
        let row: &[Value; N] = row.as_slice().try_into().map_err(|_| shape)?;
        let over = decimal(row.first().ok_or(shape)?, 2)?;
        match before {
            None if over != 0 => return Err("must start at 0".into()),
            Some(before) if over <= before => return Err("must go up".into()),
            _ => before = Some(over),
        }
        rows.push(row);
    }
    if rows.is_empty() {
        return Err(shape.into());
    }
    Ok(rows)
}

/// An exact number, in units of `places` digits after the point.
fn decimal(value: &Value, places: usize) -> std::result::Result<i64, String> {
    let text = match value {
        Value::Whole(whole) => whole.to_string(),
        Value::Text(text) => text.clone(),
        _ => return Err("must be a number".into()),
    };
    let (sign, size) = match text.strip_prefix('-') {
        Some(size) => ("-", size),
        None => ("", text.as_str()),
    };
    let (whole, fraction) = size.split_once('.').unwrap_or((size, "0"));
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole) || !digits(fraction) {
        return Err(format!("has `{text}`, which isn't a plain number"));
    }
    if fraction.len() > places {
        return Err(format!(
            "has `{text}`, which has more than {places} decimal places"
        ));
    }
    format!("{sign}{whole}{fraction:0<places$}")
        .parse()
        .map_err(|_| format!("has `{text}`, which is too large"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(declared: &str, file: &str) -> std::result::Result<String, String> {
        let input = format!("town, from = \"params/town\", years = 2024..=2025 {{ {declared} }}");
        let read = |path: &str| match path {
            "params/town/2024.json" => Ok(r#"{"old": {"source": "S", "value": 1}}"#.to_owned()),
            "params/town/2025.json" => Ok(file.to_owned()),
            _ => Err("not found".to_owned()),
        };
        expand(input.parse().unwrap(), read)
            .map(|tokens| tokens.to_string().replace(' ', ""))
            .map_err(|error| error.to_string())
    }

    /// Declares `limit` for 2025, with this file.
    fn limit(kind: &str, lines: &str) -> std::result::Result<String, String> {
        run(
            &format!("/// A limit.\nlimit: {kind} in 2025.."),
            &format!("{{\"limit\": {{{lines}}}}}"),
        )
    }

    #[test]
    fn good_files() {
        let good = [
            ("Money", r#""value": 15750"#, "Money::cents(1575000i64)"),
            ("Money", r#""value": "0.5""#, "Money::cents(50i64)"),
            ("Money", r#""value": "1.25""#, "Money::cents(125i64)"),
            ("Money", r#""value": -3000"#, "Money::cents(-300000i64)"),
            (
                "Rate",
                r#""value": "0.0765""#,
                "Rate::billionths(76500000i64)",
            ),
            ("u32", r#""value": 17"#, "17u32"),
            ("u32", r#""note": "Why.", "value": 17"#, "17u32"),
            ("Money by Size", r#""extra_large": 1"#, "Size::ExtraLarge=>"),
            (
                "Brackets",
                r#""value": [[0, "0.1"], [5, "0.2"]]"#,
                "(crate::engine::Money::cents(500i64),crate::engine::Rate::billionths(200000000i64))",
            ),
            (
                "Schedule",
                r#""value": [[0, 0, "0.1"], [5, "0.5", "0.2"]]"#,
                "(crate::engine::Money::cents(500i64),crate::engine::Money::cents(50i64),\
                 crate::engine::Rate::billionths(200000000i64),)",
            ),
        ];
        for (kind, lines, expected) in good {
            let written = limit(kind, &format!("\"source\": \"S\", {lines}")).unwrap();
            assert!(written.contains(expected), "{written}");
            assert!(written.contains("sources:&[(2025u16,\"S\")]"), "{written}");
        }
    }

    #[test]
    fn mistakes() {
        let bad = [
            (
                "Money",
                r#""source": "S", "note": 1, "value": 1"#,
                "`note` that isn't text",
            ),
            ("Money", r#""value": 1"#, "needs a `source`"),
            ("Money", r#""source": " ", "value": 1"#, "needs a `source`"),
            ("Money", r#""source": "S""#, "needs `source` and `value`"),
            (
                "Money",
                r#""source": "S", "amount": 1"#,
                "needs `source` and `value`",
            ),
            (
                "Money",
                r#""source": "S", "value": 1, "extra": 2"#,
                "needs `source` and `value`",
            ),
            (
                "Rate",
                r#""source": "S", "value": 0.0765"#,
                "floating point `0.0765`",
            ),
            (
                "Rate",
                r#""source": "S", "value": "7.65%""#,
                "isn't a plain number",
            ),
            (
                "Rate",
                r#""source": "S", "value": ".5""#,
                "isn't a plain number",
            ),
            (
                "Money",
                r#""source": "S", "value": "1.005""#,
                "more than 2 decimal places",
            ),
            (
                "Money",
                r#""source": "S", "value": "99999999999999999999""#,
                "too large",
            ),
            ("Money", r#""source": "S", "value": true"#, "boolean `true`"),
            (
                "u32",
                r#""source": "S", "value": -1"#,
                "must be a whole number",
            ),
            (
                "Money by Size",
                r#""source": "S", "small": 1.5"#,
                "floating point `1.5`",
            ),
            (
                "Brackets",
                r#""source": "S", "value": 5"#,
                "must be a list like",
            ),
            (
                "Brackets",
                r#""source": "S", "value": []"#,
                "must be a list like",
            ),
            (
                "Brackets",
                r#""source": "S", "value": [[0]]"#,
                "must be a list like",
            ),
            (
                "Brackets",
                r#""source": "S", "value": [[1, "0.1"]]"#,
                "must start at 0",
            ),
            (
                "Brackets",
                r#""source": "S", "value": [[0, "0.1"], [5, "0.2"], [5, "0.3"]]"#,
                "must go up",
            ),
            (
                "Schedule",
                r#""source": "S", "value": [[0, "0.1"]]"#,
                "must be a list like [[0, 0,",
            ),
            (
                "Schedule",
                r#""source": "S", "value": [[0, 0, "0.1"], [0, 5, "0.2"]]"#,
                "must go up",
            ),
            (
                "f64",
                r#""source": "S", "value": 1"#,
                "Money, Rate, u32, Brackets or Schedule",
            ),
        ];
        for (kind, lines, expected) in bad {
            let error = limit(kind, lines).unwrap_err();
            assert!(error.contains(expected), "{lines}: {error}");
        }
    }

    #[test]
    fn years_must_match_the_files() {
        let missing = run("/// Old.\nold: Money", "{}").unwrap_err();
        assert_eq!(missing, "params/town/2025.json: `old` is missing");
        assert!(run("/// Old.\nold: Money in 2024..=2024", "{}").is_ok());
        let extra = run(
            "/// Old.\nold: Money in 2025..",
            r#"{"old": {"source": "S", "value": 2}}"#,
        );
        assert!(extra.unwrap_err().contains("isn't declared for 2024"));
        let none = run("/// Old.\nnever: Money in 2030..", "{}").unwrap_err();
        assert!(none.contains("covers none of these years"));
        let twice = run("/// A.\na: Money in 2025.., /// A.\na: Money", "{}").unwrap_err();
        assert!(twice.contains("twice"));

        let input = "town, from = \"params/town\", years = 2025..=2026 {}";
        let error = expand(input.parse().unwrap(), |file| {
            if file.contains("2025") {
                Ok("{}".to_owned())
            } else {
                Err("not found".into())
            }
        });
        assert_eq!(
            error.unwrap_err().to_string(),
            "params/town/2026.json: not found"
        );
    }
}
