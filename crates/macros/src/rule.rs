//! `#[rule]` and `unsupported!`.

use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::parse::{ParseStream, Parser};
use syn::spanned::Spanned;
use syn::{Error, Expr, FnArg, Ident, ItemFn, Path, Result, ReturnType};

use crate::parse::{Setting, Years, fact_name, item, settings, text};

pub fn rule(about: TokenStream, function: TokenStream) -> Result<TokenStream> {
    let function: ItemFn = syn::parse2(function)?;
    let name = &function.sig.ident;

    let mut fact = Setting::new("fact");
    let mut scope = Setting::new("scope");
    let mut years = Setting::new("years");
    let mut cite = Setting::new("cite");
    let known = "`fact`, `scope`, `years` and `cite`";
    let parse = |input: ParseStream| {
        settings(input, known, |name, input| {
            Ok(fact.read(name, input, item::<Path>)?
                || scope.read(name, input, item::<Path>)?
                || years.read(name, input, item::<Years>)?
                || cite.read(name, input, text)?)
        })
    };
    parse.parse2(about)?;
    let span = name.span();
    let fact = fact.required(span, "Say which fact this produces, as in `fact = us::Agi`")?;
    let scope = scope.required(
        span,
        "Say what this is worked out for, as in `scope = Return`",
    )?;
    let years = years.required(
        span,
        "Say which tax years this covers, as in `years = 2018..`",
    )?;
    let cite = cite.required(
        span,
        "Name the section of the official source that this rule follows",
    )?;

    let mut inputs = Vec::new();
    for parameter in &function.sig.inputs {
        match parameter {
            FnArg::Typed(parameter) => inputs.push(&parameter.ty),
            FnArg::Receiver(receiver) => {
                return Err(Error::new(receiver.span(), "a rule is a plain function"));
            }
        }
    }
    if inputs.is_empty() {
        let message = "a rule needs at least one input. Declare yearly numbers with `params!`";
        return Err(Error::new(span, message));
    }
    let ReturnType::Type(_, returns) = &function.sig.output else {
        return Err(Error::new(span, "a rule returns `Eval<...>`"));
    };

    // Pointing at the return type makes the compiler's message about a wrong type useful.
    let check = quote_spanned! {returns.span()=>
        let result: crate::engine::Eval<<#fact as crate::engine::Fact>::Value> = result;
    };
    let reads: Vec<_> = inputs
        .iter()
        .map(|input| {
            quote_spanned!(input.span()=> <#input as crate::engine::Input>::read(source, subject))
        })
        .collect();
    let body = quote! {
        #function
        let result = #name(#(#reads),*);
        #check
        result.map(crate::engine::FactValue::into_value)
    };
    Ok(constant(&Constant {
        vis: &function.vis,
        name,
        fact: &fact,
        scope: quote!(<#scope as crate::engine::ScopeName>::SCOPE),
        years: &years,
        basis: quote!(crate::engine::Basis::Cite(#cite)),
        inputs: quote!(&[#(<#inputs as crate::engine::Input>::READS),*]),
        params: quote!(&[#(<#inputs as crate::engine::Input>::PARAMS),*]),
        body,
    }))
}

pub fn unsupported(input: TokenStream) -> Result<TokenStream> {
    let mut fact = Setting::new("fact");
    let mut years = Setting::new("years");
    let mut applies_if = Setting::new("applies_if");
    let mut otherwise = Setting::new("otherwise");
    let mut effect = Setting::new("effect");
    let mut reason = Setting::new("reason");
    let known = "`fact`, `years`, `applies_if`, `otherwise`, `effect` and `reason`";
    let parse = |input: ParseStream| {
        settings(input, known, |name, input| {
            Ok(fact.read(name, input, item::<Path>)?
                || years.read(name, input, item::<Years>)?
                || applies_if.read(name, input, item::<Path>)?
                || otherwise.read(name, input, item::<Expr>)?
                || effect.read(name, input, item::<Ident>)?
                || reason.read(name, input, text)?)
        })
    };
    parse.parse2(input)?;
    let span = Span::call_site();
    let fact = fact.required(span, "Say which fact we can't work out")?;
    let years = years.required(
        span,
        "Say which tax years this covers, as in `years = 2024..`",
    )?;
    let applies_if = applies_if.required(
        span,
        "Name the yes-or-no fact that detects this, so that users are always told",
    )?;
    let otherwise = otherwise.required(span, "Give the value when it doesn't apply")?;
    let effect = effect.required(span, "Use `MayOverpay`, `MayUnderpay` or `Unclear`")?;
    let reason = reason.required(span, "Tell the user what we can't do")?;
    if !["MayOverpay", "MayUnderpay", "Unclear"]
        .iter()
        .any(|known| effect == known)
    {
        let message = "use `MayOverpay`, `MayUnderpay` or `Unclear`";
        return Err(Error::new(effect.span(), message));
    }

    let Some(last) = fact.segments.last() else {
        return Err(Error::new(fact.span(), "expected a fact"));
    };
    let name = fact_name(&last.ident);
    let effect = quote!(crate::engine::Effect::#effect);
    Ok(constant(&Constant {
        vis: &syn::parse_quote!(pub),
        name: &name,
        fact: &fact,
        scope: quote!(<#fact as crate::engine::Fact>::SCOPE),
        years: &years,
        basis: quote! {
            crate::engine::Basis::Unsupported {
                applies_if: <#applies_if as crate::engine::Fact>::KEY,
                reason: #reason,
                effect: #effect,
            }
        },
        inputs: quote!(&[<crate::engine::In<#applies_if> as crate::engine::Input>::READS]),
        params: quote!(&[]),
        body: quote! {
            crate::engine::run_unsupported::<#fact, #applies_if>(
                source, subject, #otherwise, #reason, #effect,
            )
        },
    }))
}

struct Constant<'a> {
    vis: &'a syn::Visibility,
    name: &'a Ident,
    fact: &'a Path,
    scope: TokenStream,
    years: &'a Years,
    basis: TokenStream,
    inputs: TokenStream,
    params: TokenStream,
    body: TokenStream,
}

fn constant(parts: &Constant) -> TokenStream {
    let Constant {
        vis,
        name,
        fact,
        scope,
        years,
        basis,
        inputs,
        params,
        body,
    } = parts;
    let years = years.tokens();
    let text = name.to_string();
    // Uppercase, so that another rule here can still have an input with the same name.
    let constant = Ident::new(&text.to_uppercase(), name.span());
    let same_scope = quote_spanned! {fact.span()=>
        const _: () = crate::engine::check_scope(#scope, <#fact as crate::engine::Fact>::SCOPE);
    };
    let can_read = quote_spanned! {name.span()=>
        const _: () = crate::engine::check_reads(#scope, #inputs);
    };
    quote! {
        #vis const #constant: crate::engine::Rule = {
            #same_scope
            #can_read
            fn run(
                source: &dyn crate::engine::Source,
                subject: &crate::engine::Subject,
            ) -> crate::engine::Eval<crate::engine::Value> {
                #body
            }
            crate::engine::Rule {
                name: #text,
                fact: <#fact as crate::engine::Fact>::KEY,
                scope: #scope,
                years: #years,
                basis: #basis,
                inputs: #inputs,
                params: #params,
                run,
            }
        };
    }
}
