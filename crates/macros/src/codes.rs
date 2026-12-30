//! `codes!` and `choice!`.

use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{ParseStream, Parser};
use syn::{Attribute, Error, Ident, Result, Token, braced};

use crate::facts::scope;
use crate::parse::{Name, Notes, Years, fact_name, type_name};

struct Code {
    name: Ident,
    years: Years,
}

fn members(input: ParseStream) -> Result<Vec<Code>> {
    let content;
    braced!(content in input);
    let mut codes: Vec<Code> = Vec::new();
    while !content.is_empty() {
        let name = content.parse::<Ident>()?;
        if codes.iter().any(|code| code.name == name) {
            return Err(Error::new(name.span(), format!("`{name}` is listed twice")));
        }
        let years = if content.peek(Token![:]) {
            content.parse::<Token![:]>()?;
            content.parse()?
        } else {
            Years::all()
        };
        codes.push(Code { name, years });
        if !content.is_empty() {
            content.parse::<Token![,]>()?;
        }
    }
    Ok(codes)
}

/// The type, with `text` giving how each member is written in a saved return.
fn write(ty: &Ident, about: &str, codes: &[Code], text: impl Fn(&Ident) -> String) -> TokenStream {
    let names: Vec<_> = codes.iter().map(|code| &code.name).collect();
    let texts: Vec<_> = codes.iter().map(|code| text(&code.name)).collect();
    let years = codes.iter().map(|code| code.years.tokens());
    quote! {
        #[doc = #about]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum #ty { #(#names),* }

        impl crate::engine::FactValue for #ty {
            const KIND: crate::engine::Kind = crate::engine::Kind::Code(&[
                #(crate::engine::CodeInfo { text: #texts, years: #years }),*
            ]);

            fn into_value(self) -> crate::engine::Value {
                crate::engine::Value::Code(match self { #(Self::#names => #texts),* })
            }

            fn from_value(value: crate::engine::Value) -> Option<Self> {
                match value {
                    #(crate::engine::Value::Code(#texts) => Some(Self::#names),)*
                    _ => None,
                }
            }
        }
    }
}

pub fn codes(input: TokenStream) -> Result<TokenStream> {
    let parse = |input: ParseStream| {
        let attributes = input.call(Attribute::parse_outer)?;
        let ty = input.parse::<Ident>()?;
        let notes = Notes::read(&attributes, &ty)?;
        Ok((ty, notes, members(input)?))
    };
    let (ty, notes, codes) = parse.parse2(input)?;
    Ok(write(&ty, &notes.about, &codes, Ident::to_string))
}

pub fn choice(input: TokenStream) -> Result<TokenStream> {
    let parse = |input: ParseStream| {
        let attributes = input.call(Attribute::parse_outer)?;
        let (namespace, name) = input.parse::<Name>()?.split_last()?;
        let notes = Notes::read(&attributes, &name)?;
        let scope = scope(input)?;
        let codes = members(input)?;
        if codes.len() < 2 {
            return Err(Error::new(
                name.span(),
                "a choice needs at least two options",
            ));
        }
        Ok((namespace.text(), name, notes, scope, codes))
    };
    let (namespace, name, notes, scope, codes) = parse.parse2(input)?;
    let (ty, about) = (type_name(&name), &notes.about);
    let key = format!("{namespace}.{name}");
    let options = write(&ty, about, &codes, |option| fact_name(option).to_string());
    Ok(quote! {
        #options

        impl crate::engine::Fact for #ty {
            type Value = Self;
            const KEY: crate::engine::FactKey = crate::engine::FactKey::declared(#key);
            const SCOPE: crate::engine::Scope = #scope;
            const INFO: crate::engine::FactInfo = crate::engine::FactInfo {
                key: Self::KEY,
                scope: Self::SCOPE,
                kind: <Self as crate::engine::FactValue>::KIND,
                about: #about,
                paper: &[],
                choice: true,
            };
        }
    })
}
