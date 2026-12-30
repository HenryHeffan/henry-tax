//! `facts!` and `list!`.

use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream, Parser};
use syn::{Attribute, Error, Ident, Result, Token, Type, braced, token};

use crate::parse::{Name, Notes, check_name, type_name};

/// One fact inside `facts!` or `list!`.
struct Field {
    notes: Notes,
    name: Ident,
    value: Type,
}

impl Field {
    fn after_name(attributes: &[Attribute], name: Ident, input: ParseStream) -> Result<Self> {
        Ok(Self {
            notes: Notes::read(attributes, &name)?,
            name,
            value: input.parse()?,
        })
    }

    /// `path` leads from where the macro is used to the module that holds the fact's type. The
    /// implementation stays outside that module, so that the value's type means what the author
    /// of the macro call can see, even if a field has the same name.
    fn implement(&self, path: &TokenStream, prefix: &str, scope: &TokenStream) -> TokenStream {
        let ty = type_name(&self.name);
        let (about, paper, value) = (&self.notes.about, &self.notes.paper, &self.value);
        let (ask, hint) = (self.notes.ask(), self.notes.hint());
        let key = format!("{prefix}.{}", self.name);
        quote! {
            impl crate::engine::Fact for #path #ty {
                type Value = #value;
                const KEY: crate::engine::FactKey = crate::engine::FactKey::declared(#key);
                const SCOPE: crate::engine::Scope = #scope;
                const INFO: crate::engine::FactInfo = crate::engine::FactInfo {
                    key: Self::KEY,
                    scope: Self::SCOPE,
                    kind: <#value as crate::engine::FactValue>::KIND,
                    about: #about,
                    paper: &[#(#paper),*],
                    ask: #ask,
                    hint: #hint,
                    choice: false,
                };
            }
        }
    }

    fn define(&self) -> TokenStream {
        let ty = type_name(&self.name);
        let about = &self.notes.about;
        quote! {
            #[doc = #about]
            #[derive(Clone, Copy, Debug)]
            pub struct #ty;
        }
    }
}

fn unique<'a>(names: impl IntoIterator<Item = &'a Ident>) -> Result<()> {
    let mut seen = std::collections::HashSet::new();
    for name in names {
        if !seen.insert(name.to_string()) {
            return Err(Error::new(
                name.span(),
                format!("`{name}` is declared twice"),
            ));
        }
    }
    Ok(())
}

pub fn facts(input: TokenStream) -> Result<TokenStream> {
    let parse = |input: ParseStream| {
        let name = input.parse::<Name>()?;
        let scope = scope(input)?;
        let content;
        braced!(content in input);
        let mut fields = Vec::new();
        while !content.is_empty() {
            let attributes = content.call(Attribute::parse_outer)?;
            let name = content.parse::<Ident>()?;
            check_name(&name)?;
            content.parse::<Token![:]>()?;
            fields.push(Field::after_name(&attributes, name, &content)?);
            comma(&content)?;
        }
        Ok((name, scope, fields))
    };
    let (name, scope, fields) = parse.parse2(input)?;
    unique(fields.iter().map(|field| &field.name))?;

    // The namespace is the module this is written in. Any further parts become modules.
    let modules = name.after_namespace();
    let path = quote!(#(#modules::)*);
    let types = fields.iter().map(Field::define);
    let implementations = fields
        .iter()
        .map(|field| field.implement(&path, &name.text(), &scope));
    let names = fields.iter().map(|field| type_name(&field.name));
    let inside = quote! {
        #(#types)*
        /// Every fact declared here.
        pub const FACTS: &[crate::engine::FactInfo] =
            &[#(<#names as crate::engine::Fact>::INFO),*];
    };
    let inside = modules.iter().rev().fold(inside, |inside, module| {
        let about = format!("Facts whose names start with `{}`.", name.text());
        quote!(#[doc = #about] pub mod #module { #inside })
    });
    Ok(quote! {
        #inside
        #(#implementations)*
    })
}

/// `, scope = Return`
pub fn scope(input: ParseStream) -> Result<TokenStream> {
    input.parse::<Token![,]>()?;
    let word = input.parse::<Ident>()?;
    if word != "scope" {
        return Err(Error::new(
            word.span(),
            "expected `scope = `, as in `scope = Return`",
        ));
    }
    input.parse::<Token![=]>()?;
    // A path and not any type, because `Return { ... }` must stop at the brace.
    let scope = input.parse::<syn::Path>()?;
    Ok(quote!(<#scope as crate::engine::ScopeName>::SCOPE))
}

fn comma(input: ParseStream) -> Result<()> {
    if !input.is_empty() {
        input.parse::<Token![,]>()?;
    }
    Ok(())
}

struct Fields {
    facts: Vec<Field>,
    lists: Vec<Nested>,
}

/// A list inside a document, such as the state rows on a W-2.
struct Nested {
    notes: Notes,
    name: Ident,
    fields: Fields,
}

impl Fields {
    fn parse(input: ParseStream, nested: bool) -> Result<Self> {
        let content;
        braced!(content in input);
        let (mut facts, mut lists) = (Vec::new(), Vec::new());
        while !content.is_empty() {
            let attributes = content.call(Attribute::parse_outer)?;
            let name = content.parse::<Ident>()?;
            check_name(&name)?;
            if name == "complete" {
                let message = "every list already has `complete`, which says it is finished";
                return Err(Error::new(name.span(), message));
            }
            content.parse::<Token![:]>()?;
            if content.peek(token::Brace) {
                if nested {
                    let message = "lists can only be nested two deep";
                    return Err(Error::new(name.span(), message));
                }
                lists.push(Nested {
                    notes: Notes::read(&attributes, &name)?,
                    fields: Self::parse(&content, true)?,
                    name,
                });
            } else {
                facts.push(Field::after_name(&attributes, name, &content)?);
            }
            comma(&content)?;
        }
        let names = facts.iter().map(|field| &field.name);
        unique(names.chain(lists.iter().map(|list| &list.name)))?;
        Ok(Self { facts, lists })
    }
}

struct List {
    namespace: String,
    list: Nested,
    owner: Option<Ident>,
}

impl Parse for List {
    fn parse(input: ParseStream) -> Result<Self> {
        let attributes = input.call(Attribute::parse_outer)?;
        let (namespace, name) = input.parse::<Name>()?.split_last()?;
        let mut owner = None;
        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
            let word = input.parse::<Ident>()?;
            if word != "belongs_to" {
                let message = "expected `belongs_to = `, and the field that says whose it is";
                return Err(Error::new(word.span(), message));
            }
            input.parse::<Token![=]>()?;
            owner = Some(input.parse::<Ident>()?);
        }
        let list = Nested {
            notes: Notes::read(&attributes, &name)?,
            name,
            fields: Fields::parse(input, false)?,
        };
        if let Some(owner) = &owner
            && !list.fields.facts.iter().any(|field| field.name == *owner)
        {
            return Err(Error::new(
                owner.span(),
                format!("there is no field called `{owner}`"),
            ));
        }
        Ok(Self {
            namespace: namespace.text(),
            list,
            owner,
        })
    }
}

/// The parts that `list!` writes, gathered from every level.
#[derive(Default)]
struct Output {
    /// Goes where the macro is used.
    outside: TokenStream,
    /// The `INFO` of every fact.
    infos: Vec<TokenStream>,
    /// A `ListInfo` for this list and each one inside it.
    lists: Vec<TokenStream>,
}

impl Nested {
    /// Returns what goes in the module that holds this list, and adds the rest to `output`.
    ///
    /// `path` leads to that module, and `parent` is the scope of whatever holds the list.
    fn write(
        &self,
        path: &TokenStream,
        namespace: &str,
        outer: Option<&str>,
        parent: &TokenStream,
        extra: &TokenStream,
        output: &mut Output,
    ) -> TokenStream {
        let (module, list) = (&self.name, type_name(&self.name));
        let about = &self.notes.about;
        let key = match outer {
            Some(outer) => format!("{outer}.{module}"),
            None => module.to_string(),
        };
        let prefix = format!("{namespace}.{key}");
        let inside = quote!(#path #module::);
        let scope = quote! {
            crate::engine::Scope::Item(crate::engine::ListKey::declared(#key))
        };

        let complete = Field {
            notes: Notes {
                about: format!("Whether every item is listed: {about}"),
                paper: Vec::new(),
                ask: self.notes.ask.clone(),
                hint: self.notes.hint.clone(),
            },
            name: format_ident!("complete", span = Span::call_site()),
            value: syn::parse_quote!(bool),
        };
        let mut types = complete.define();
        output.outside.extend(quote! {
            impl crate::engine::ScopeName for #path #list {
                const SCOPE: crate::engine::Scope = #scope;
            }
        });
        output.add(&complete, &inside, &prefix, parent);
        // Only an outermost list says whose its items are, in the constant written beside this.
        let owner = if outer.is_none() {
            quote!(BELONGS_TO)
        } else {
            quote!(None)
        };
        output.lists.push(quote! {
            crate::engine::ListInfo {
                scope: #scope,
                complete: <super::#inside Complete as crate::engine::Fact>::KEY,
                belongs_to: #owner,
                about: #about,
                paper: super::#inside PAPER,
            }
        });
        for field in &self.fields.facts {
            types.extend(field.define());
            output.add(field, &inside, &prefix, &scope);
        }
        for nested in &self.fields.lists {
            types.extend(nested.write(&inside, namespace, Some(&key), &scope, &quote!(), output));
        }
        let paper = &self.notes.paper;
        quote! {
            #[doc = #about]
            #[derive(Clone, Copy, Debug)]
            pub struct #list;

            #[doc = #about]
            pub mod #module {
                #types
                #extra

                /// The boxes or lines this list is copied from.
                pub const PAPER: &[(crate::engine::Years, &str)] = &[#(#paper),*];
            }
        }
    }
}

impl Output {
    fn add(&mut self, field: &Field, path: &TokenStream, prefix: &str, scope: &TokenStream) {
        self.outside.extend(field.implement(path, prefix, scope));
        let ty = type_name(&field.name);
        self.infos
            .push(quote!(<super::#path #ty as crate::engine::Fact>::INFO));
    }
}

pub fn list(input: TokenStream) -> Result<TokenStream> {
    let List {
        namespace,
        list,
        owner,
    } = syn::parse2(input)?;
    let owner = match owner {
        Some(owner) => {
            let owner = type_name(&owner);
            quote!(Some(<#owner as crate::engine::Fact>::KEY))
        }
        None => quote!(None),
    };
    // `FACTS` needs the output of the whole list, so it is written with a first pass.
    let household = quote!(crate::engine::Scope::Household);
    let mut first = Output::default();
    list.write(
        &quote!(),
        &namespace,
        None,
        &household,
        &quote!(),
        &mut first,
    );
    let (infos, lists) = (&first.infos, &first.lists);
    let extra = quote! {
        /// Every fact in this list and the lists inside it.
        pub const FACTS: &[crate::engine::FactInfo] = &[#(#infos),*];

        /// This list and the lists inside it.
        pub const LISTS: &[crate::engine::ListInfo] = &[#(#lists),*];

        /// The fact that says which person an item belongs to.
        pub const BELONGS_TO: Option<crate::engine::FactKey> = #owner;
    };
    let mut output = Output::default();
    let module = list.write(&quote!(), &namespace, None, &household, &extra, &mut output);
    let outside = output.outside;
    Ok(quote! {
        #module
        #outside
    })
}
