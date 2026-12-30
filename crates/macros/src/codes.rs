//! `codes!`, `choice!` and `outcomes!`.

use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{ParseStream, Parser};
use syn::{Attribute, Error, Ident, LitStr, Path, Result, Token, braced};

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
        let notes = Notes::read(&attributes, &ty)?.only_about(&ty)?;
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
    let (ty, about, ask) = (type_name(&name), &notes.about, notes.ask());
    let hint = notes.hint();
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
                ask: #ask,
                hint: #hint,
                choice: true,
            };
        }
    })
}

/// What becomes of each code: the rule that reads it, or why it has no effect.
pub fn outcomes(input: TokenStream) -> Result<TokenStream> {
    let parse = |input: ParseStream| {
        let ty = input.parse::<Path>()?;
        let content;
        braced!(content in input);
        let mut codes = Vec::new();
        let mut outcomes = Vec::new();
        while !content.is_empty() {
            let code = content.parse::<Ident>()?;
            content.parse::<Token![=>]>()?;
            let outcome = if content.peek(LitStr) {
                let reason = crate::parse::text(&content)?;
                quote!(crate::engine::Outcome::NoEffect(#reason))
            } else {
                let rule = content.parse::<Path>()?;
                quote!(crate::engine::Outcome::Rule(#rule))
            };
            let text = code.to_string();
            outcomes.push(quote!((#text, #outcome)));
            codes.push(code);
            if !content.is_empty() {
                content.parse::<Token![,]>()?;
            }
        }
        Ok((ty, codes, outcomes))
    };
    let (ty, codes, outcomes) = parse.parse2(input)?;
    let Some(last) = ty.segments.last() else {
        return Err(Error::new_spanned(ty, "name a set of codes"));
    };
    let name = fact_name(&last.ident).to_string().to_uppercase();
    let name = Ident::new(&format!("{name}_OUTCOMES"), last.ident.span());
    Ok(quote! {
        /// What becomes of each code.
        pub const #name: crate::engine::CodeOutcomes = {
            // The compiler names any code that is left out.
            #[allow(dead_code)]
            fn every_code(code: #ty) {
                match code { #(#ty::#codes => {})* }
            }
            crate::engine::CodeOutcomes {
                codes: <#ty as crate::engine::FactValue>::KIND,
                outcomes: &[#(#outcomes),*],
            }
        };
    })
}
