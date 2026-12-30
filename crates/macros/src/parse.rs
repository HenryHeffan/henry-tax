//! Pieces of syntax that several macros share.

use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{Attribute, Error, Expr, Ident, Lit, LitInt, LitStr, Meta, RangeLimits, Result, Token};

/// `2018..` or `2018..=2024`.
#[derive(Clone)]
pub struct Years(TokenStream);

impl Parse for Years {
    fn parse(input: ParseStream) -> Result<Self> {
        let first = input.parse::<LitInt>().map_err(|error| {
            Error::new(
                error.span(),
                "years start with a tax year, as in `2018..` or `2018..=2024`",
            )
        })?;
        let limits = input.parse::<RangeLimits>()?;
        let first_year = year(&first)?;
        let last = match limits {
            RangeLimits::HalfOpen(dots) => {
                if input.peek(LitInt) {
                    let message = "write `..=` before the last year, so that it's clearly included";
                    return Err(Error::new(dots.span(), message));
                }
                quote!(None)
            }
            RangeLimits::Closed(_) => {
                let last = input.parse::<LitInt>()?;
                let last_year = year(&last)?;
                if last_year < first_year {
                    return Err(Error::new(last.span(), "the last year is before the first"));
                }
                quote!(Some(#last_year))
            }
        };
        Ok(Self(quote! {
            crate::engine::Years { first: #first_year, last: #last }
        }))
    }
}

impl Years {
    /// For something that is the same in every year.
    pub fn all() -> Self {
        Self(quote!(crate::engine::Years {
            first: 0,
            last: None
        }))
    }

    pub fn tokens(&self) -> &TokenStream {
        &self.0
    }
}

fn year(literal: &LitInt) -> Result<u16> {
    let year = literal.base10_parse()?;
    if (1913..2100).contains(&year) {
        Ok(year)
    } else {
        Err(Error::new(literal.span(), "this isn't a tax year"))
    }
}

/// A setting in a macro, read once by name.
pub struct Setting<T> {
    name: &'static str,
    value: Option<T>,
}

impl<T> Setting<T> {
    pub fn new(name: &'static str) -> Self {
        Self { name, value: None }
    }

    /// Reads the value, if this is the setting called `name`.
    pub fn read(
        &mut self,
        name: &Ident,
        input: ParseStream,
        parse: impl FnOnce(ParseStream) -> Result<T>,
    ) -> Result<bool> {
        if name != self.name {
            return Ok(false);
        }
        if self.value.is_some() {
            return Err(Error::new(name.span(), format!("`{name}` is given twice")));
        }
        self.value = Some(parse(input)?);
        Ok(true)
    }

    /// The value, or an error that says why it's needed.
    pub fn required(self, span: Span, example: &str) -> Result<T> {
        let name = self.name;
        self.value
            .ok_or_else(|| Error::new(span, format!("`{name}` is missing. {example}")))
    }
}

/// Reads `name = value` pairs. `read` returns false for a name it doesn't know.
pub fn settings(
    input: ParseStream,
    known: &str,
    mut read: impl FnMut(&Ident, ParseStream) -> Result<bool>,
) -> Result<()> {
    while !input.is_empty() {
        let name = input.parse::<Ident>()?;
        input.parse::<Token![=]>()?;
        if !read(&name, input)? {
            let message = format!("there is no `{name}` here. Use {known}");
            return Err(Error::new(name.span(), message));
        }
        if !input.is_empty() {
            input.parse::<Token![,]>()?;
        }
    }
    Ok(())
}

/// Any one piece of syntax.
pub fn item<T: Parse>(input: ParseStream) -> Result<T> {
    input.parse()
}

/// Text that says something.
pub fn text(input: ParseStream) -> Result<LitStr> {
    let text = input.parse::<LitStr>()?;
    if text.value().trim().is_empty() {
        return Err(Error::new(text.span(), "this can't be empty"));
    }
    Ok(text)
}

/// A dotted name such as `us` or `facts.w2s`.
pub struct Name {
    parts: Vec<Ident>,
}

impl Parse for Name {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut parts = vec![input.parse()?];
        while input.peek(Token![.]) {
            input.parse::<Token![.]>()?;
            parts.push(input.parse()?);
        }
        for part in &parts {
            check_name(part)?;
        }
        Ok(Self { parts })
    }
}

impl Name {
    pub fn text(&self) -> String {
        let parts: Vec<String> = self.parts.iter().map(Ident::to_string).collect();
        parts.join(".")
    }

    /// The parts after the first.
    pub fn after_namespace(&self) -> &[Ident] {
        self.parts.get(1..).unwrap_or_default()
    }

    /// Splits `facts.w2s` into `facts` and `w2s`.
    pub fn split_last(mut self) -> Result<(Self, Ident)> {
        let whole = self.text();
        match self.parts.pop() {
            Some(last) if !self.parts.is_empty() => Ok((self, last)),
            last => Err(Error::new(
                last.map_or_else(Span::call_site, |last| last.span()),
                format!("start the name with its namespace, as in `facts.{whole}`"),
            )),
        }
    }
}

/// Names are written like `taxable_income`.
pub fn check_name(name: &Ident) -> Result<()> {
    let text = name.to_string();
    let valid = text.starts_with(|c: char| c.is_ascii_lowercase())
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if valid {
        return Ok(());
    }
    let message = "use lowercase letters, digits and underscores, as in `taxable_income`";
    Err(Error::new(name.span(), message))
}

/// `taxable_income` to `TaxableIncome`.
pub fn type_name(name: &Ident) -> Ident {
    let mut result = String::new();
    for part in name.to_string().split('_') {
        let mut letters = part.chars();
        result.extend(letters.next().map(|first| first.to_ascii_uppercase()));
        result.extend(letters);
    }
    format_ident!("{result}", span = name.span())
}

/// `TaxableIncome` to `taxable_income`.
pub fn fact_name(name: &Ident) -> Ident {
    let mut result = String::new();
    for letter in name.to_string().chars() {
        if letter.is_ascii_uppercase() && !result.is_empty() {
            result.push('_');
        }
        result.push(letter.to_ascii_lowercase());
    }
    format_ident!("{result}", span = name.span())
}

/// A description, which every fact needs, and what else was said about it.
pub struct Notes {
    pub about: String,
    /// Pairs of years and a box label.
    pub paper: Vec<TokenStream>,
    /// A plain question that gets the answer from a person.
    pub ask: Option<LitStr>,
    /// What helps to answer it, in sentences.
    pub hint: Option<LitStr>,
}

impl Notes {
    /// Reads `/// text`, `#[ask("...?")]` or `#[ask("...?", "Hint.")]`, and `#[paper(...)]`.
    pub fn read(attributes: &[Attribute], what: &Ident) -> Result<Self> {
        let mut lines = Vec::new();
        let mut paper = Vec::new();
        let mut ask = None;
        let mut hint = None;
        for attribute in attributes {
            if attribute.path().is_ident("doc") {
                if let Meta::NameValue(pair) = &attribute.meta
                    && let Expr::Lit(literal) = &pair.value
                    && let Lit::Str(line) = &literal.lit
                {
                    lines.push(line.value().trim().to_owned());
                }
            } else if attribute.path().is_ident("paper") {
                paper = attribute.parse_args_with(paper_labels)?;
            } else if attribute.path().is_ident("ask") {
                let words =
                    attribute.parse_args_with(Punctuated::<LitStr, Token![,]>::parse_terminated)?;
                let mut words = words.into_iter();
                let question = words.next();
                let question = question
                    .ok_or_else(|| Error::new(attribute.span(), "write a question here"))?;
                if !question.value().trim_end().ends_with('?') {
                    let message = "write a question, ending with a question mark";
                    return Err(Error::new(question.span(), message));
                }
                hint = words.next();
                if let Some(hint) = &hint
                    && !hint.value().ends_with('.')
                {
                    return Err(Error::new(hint.span(), "write a hint in whole sentences"));
                }
                if let Some(more) = words.next() {
                    let message = "only a question and one hint can go here";
                    return Err(Error::new(more.span(), message));
                }
                ask = Some(question);
            } else {
                let message =
                    "only a `///` description, `#[ask(...)]` and `#[paper(...)]` can go here";
                return Err(Error::new(attribute.span(), message));
            }
        }
        let about = lines.join(" ").trim().to_owned();
        if about.is_empty() {
            let message = format!("say what `{what}` is, in a `///` line above it");
            return Err(Error::new(what.span(), message));
        }
        Ok(Self {
            about,
            paper,
            ask,
            hint,
        })
    }
}

impl Notes {
    /// For a kind of thing that can't have a question or a box.
    pub fn only_about(self, what: &Ident) -> Result<Self> {
        if self.ask.is_none() && self.paper.is_empty() {
            return Ok(self);
        }
        let message = "only a `///` description can go here";
        Err(Error::new(what.span(), message))
    }

    /// The question as an `Option<&str>`.
    pub fn ask(&self) -> TokenStream {
        match &self.ask {
            Some(question) => quote!(Some(#question)),
            None => quote!(None),
        }
    }

    /// What helps to answer the question, as an `Option<&str>`.
    pub fn hint(&self) -> TokenStream {
        match &self.hint {
            Some(hint) => quote!(Some(#hint)),
            None => quote!(None),
        }
    }
}

/// `"1"`, or `2023..=2025 => "14", 2026.. => "14a"`.
fn paper_labels(input: ParseStream) -> Result<Vec<TokenStream>> {
    if input.peek(LitStr) {
        let label = text(input)?;
        let years = Years::all().0;
        return Ok(vec![quote!((#years, #label))]);
    }
    let mut labels = Vec::new();
    while !input.is_empty() {
        let years = input.parse::<Years>()?.0;
        input.parse::<Token![=>]>()?;
        let label = text(input)?;
        labels.push(quote!((#years, #label)));
        if !input.is_empty() {
            input.parse::<Token![,]>()?;
        }
    }
    if labels.is_empty() {
        return Err(input.error("give the box, as in `#[paper(\"1\")]`"));
    }
    Ok(labels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_convert_both_ways() {
        for (name, ty) in [
            ("agi", "Agi"),
            ("taxable_income", "TaxableIncome"),
            ("w2s", "W2s"),
        ] {
            assert_eq!(type_name(&format_ident!("{name}")).to_string(), ty);
            assert_eq!(fact_name(&format_ident!("{ty}")).to_string(), name);
        }
    }

    #[test]
    fn years() {
        for good in ["2018..", "2018..=2024", "2024..=2024"] {
            assert!(syn::parse_str::<Years>(good).is_ok(), "{good}");
        }
        for bad in [
            "..2024",
            "2018..2024",
            "2024..=2018",
            "18..",
            "20180..",
            "2018",
            "2100..",
        ] {
            assert!(syn::parse_str::<Years>(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn names() {
        for good in ["agi", "roth_ira", "tax_2"] {
            assert!(check_name(&format_ident!("{good}")).is_ok(), "{good}");
        }
        for bad in ["Agi", "_x", "aGi"] {
            assert!(check_name(&format_ident!("{bad}")).is_err(), "{bad}");
        }
    }
}
