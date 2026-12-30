//! The shape of every reply. The web app's TypeScript types are generated from these.

use serde::Serialize;
#[cfg(feature = "types")]
use ts_rs::TS;

use crate::engine::{self, Effect, FactRef, Kind};
use crate::save::Json;

/// The replies about PDF forms, which are only there with the `pdf` feature.
#[cfg(feature = "pdf")]
pub use forms::{Address, ByHand, Filing, FormStatus, Forms, Link, Step};

/// Declares structs that become both JSON and TypeScript.
macro_rules! replies {
    ($($item:item)+) => {$(
        #[derive(Clone, Debug, Serialize)]
        #[cfg_attr(feature = "types", derive(TS))]
        $item
    )+};
}

replies! {
    /// Everything about a year that a screen needs to know.
    pub struct Description {
        /// The version of the saved return format.
        pub format: u32,
        pub year: u16,
        /// What can be answered.
        pub facts: Vec<FactDescription>,
        pub lists: Vec<ListDescription>,
        /// What is worked out.
        pub results: Vec<ResultDescription>,
        /// The returns that are prepared, with their final results.
        pub returns: Vec<Return>,
    }

    pub struct FactDescription {
        #[cfg_attr(feature = "types", ts(type = "AnswerFact"))]
        pub fact: &'static str,
        /// What it is about: `return`, `person`, `household` or a list.
        pub of: &'static str,
        /// Its name in a saved return.
        pub name: &'static str,
        pub kind: AnswerKind,
        /// The codes to choose from. Empty for other kinds.
        pub codes: Vec<&'static str>,
        pub about: &'static str,
        pub question: Option<&'static str>,
        /// What helps to answer the question.
        pub hint: Option<&'static str>,
        /// The box it is copied from.
        pub paper: Option<&'static str>,
        /// Whether `null` can be saved, to say that the box is blank on the paper.
        pub can_be_blank: bool,
        /// Whether the user picks it, rather than reporting it.
        pub choice: bool,
    }

    pub struct ListDescription {
        #[cfg_attr(feature = "types", ts(type = "ListName"))]
        pub list: &'static str,
        /// What holds the list: `household` or another list.
        pub inside: &'static str,
        /// Its name in a saved return.
        pub name: &'static str,
        /// What one item is.
        pub about: &'static str,
        /// Asks whether everything is listed.
        pub question: Option<&'static str>,
        pub paper: Option<&'static str>,
        /// The fact that says everything is listed.
        pub complete: &'static str,
        /// The fact that holds the owner's id.
        pub owner: Option<&'static str>,
    }

    pub struct ResultDescription {
        #[cfg_attr(feature = "types", ts(type = "ResultFact"))]
        pub fact: &'static str,
        pub about: &'static str,
        pub kind: AnswerKind,
    }

    pub struct Return {
        pub name: &'static str,
        #[cfg_attr(feature = "types", ts(type = "ResultFact"))]
        pub refund: &'static str,
        #[cfg_attr(feature = "types", ts(type = "ResultFact"))]
        pub owed: &'static str,
    }

    #[serde(rename_all = "snake_case")]
    pub enum AnswerKind {
        Money,
        Rate,
        YesNo,
        Count,
        Date,
        Text,
        Id,
        Code,
    }

    /// The return couldn't be read.
    pub struct Failed {
        pub problems: Vec<Problem>,
    }

    pub struct Problem {
        /// Where it is, such as `household.w2s/w1.wages`. Empty for the whole return.
        pub at: String,
        pub what: String,
    }

    pub struct Evaluated {
        pub format: u32,
        pub year: u16,
        pub results: Vec<Outcome>,
        /// Unanswered, and blocking a final result.
        pub needed: Vec<About>,
        /// Unanswered, and could still matter. Includes everything in `needed`.
        pub possible: Vec<About>,
        /// Unanswered, and no longer able to matter.
        pub not_needed: Vec<About>,
    }

    pub struct Compared {
        pub choices: Vec<ComparedChoice>,
    }

    /// What each option of a choice leads to.
    pub struct ComparedChoice {
        #[cfg_attr(feature = "types", ts(type = "AnswerFact"))]
        pub fact: &'static str,
        pub of: String,
        /// The option with the lowest total. Empty if they are equal, or if one can't be finished.
        pub best: Option<&'static str>,
        /// How much less it is than the next one.
        pub saves: Option<String>,
        pub options: Vec<ComparedOption>,
    }

    pub struct ComparedOption {
        pub option: &'static str,
        pub returns: Vec<ComparedReturn>,
        /// What all of the returns owe together. A refund is below zero.
        pub total: Option<String>,
    }

    pub struct ComparedReturn {
        pub name: &'static str,
        /// What it owes. A refund is below zero. Empty if it can't be finished yet.
        pub owed: Option<String>,
    }

    pub struct Explained {
        /// The fact that was asked about first, then everything behind it.
        pub steps: Vec<ExplainedStep>,
    }

    pub struct ExplainedStep {
        pub about: &'static str,
        pub source: Source,
        pub reads: Vec<About>,
        pub outcome: Outcome,
    }

    #[serde(rename_all = "snake_case", tag = "from")]
    pub enum Source {
        /// A rule, and the official source it follows.
        Rule { cite: &'static str },
        /// A limit on what we handle.
        Limit,
        Answer,
        Unanswered,
    }

    /// A fact, and what it is about, such as `person/p1`.
    pub struct About {
        pub fact: &'static str,
        pub of: String,
    }

    /// A result. Exactly one of `value` and `blocked` is there.
    pub struct Outcome {
        pub fact: &'static str,
        pub of: String,
        #[cfg_attr(feature = "types", ts(type = "string | number | boolean | null"))]
        pub value: Option<Json>,
        pub blocked: Option<Blocker>,
    }

    pub struct Blocker {
        pub missing: Vec<About>,
        pub unsupported: Vec<Gap>,
    }

    /// Something we can't handle.
    pub struct Gap {
        pub fact: &'static str,
        pub of: String,
        pub reason: &'static str,
        pub effect: GapEffect,
    }

    #[serde(rename_all = "snake_case")]
    pub enum GapEffect {
        /// The user would miss a benefit.
        MayOverpay,
        MayUnderpay,
        Unclear,
    }
}

#[cfg(feature = "pdf")]
mod forms {
    use serde::Serialize;
    #[cfg(feature = "types")]
    use ts_rs::TS;

    use super::{About, Blocker};

    replies! {
        pub struct Forms {
            /// In the order they are filed.
            pub forms: Vec<FormStatus>,
            /// One for each agency that a return goes to.
            pub filings: Vec<Filing>,
        }

        /// Everything that is mailed to one agency.
        pub struct Filing {
            /// As in `FormStatus`.
            pub agency: &'static str,
            pub of: String,
            /// What the agency is called.
            pub name: &'static str,
            /// Whether the return is finished, so that all of it can be printed and mailed.
            pub ready: bool,
            /// Whether there is tax to pay. `null` if that isn't known yet.
            pub owed: Option<bool>,
            /// How to print, sign and mail it. Empty until it is ready.
            pub steps: Vec<Step>,
            /// The official instructions that the steps come from.
            pub source: Link,
            pub addresses: Vec<Address>,
            pub address_cite: String,
            /// Where to look for an address that isn't here.
            pub check: Link,
        }

        pub struct Step {
            pub title: String,
            pub what: String,
            /// The official source.
            pub cite: String,
            pub link: Option<Link>,
        }

        pub struct Link {
            pub what: String,
            pub url: String,
        }

        /// Where to mail a return. An address is `null` if official sources disagree about it.
        pub struct Address {
            /// For people who live in one of these states. Empty if it is for everyone.
            pub states: Vec<String>,
            pub with_payment: Option<Vec<String>>,
            pub without_payment: Option<Vec<String>>,
        }

        /// One official form for one return.
        pub struct FormStatus {
            /// Its short name, such as `f1040`.
            pub form: &'static str,
            pub title: String,
            /// Whose form it is: `us` for federal, or the state's code, such as `ny`.
            pub agency: &'static str,
            /// The return it is for, such as `return/r1`.
            pub of: String,
            /// Where the official PDF is, inside `forms-src`. `null` if we can't fill in this form
            /// yet, not even as a draft. The user must do it, or the return isn't complete.
            pub pdf: Option<String>,
            /// The hash of that PDF. No other file can be filled in.
            pub sha256: Option<String>,
            /// Whether the return needs this form. `null` if that isn't known yet.
            pub needed: Option<bool>,
            /// Whether a final PDF can be made. A draft can be made of any form that is needed and has
            /// a PDF.
            pub ready: bool,
            pub blocked: Blocker,
            /// Results that the form can't show.
            pub problems: Vec<String>,
            /// Answers that only fill in the form. No result depends on them.
            pub details: Vec<About>,
            /// The ones among them that nobody has given, so that the PDF leaves them blank.
            pub blank: Vec<About>,
            /// What the PDF leaves for the user to fill in, even when it is final.
            pub by_hand: Vec<ByHand>,
        }

        pub struct ByHand {
            /// The line or section of the form.
            pub label: String,
            pub what: String,
        }
    }
}

#[cfg(feature = "pdf")]
impl Failed {
    /// Every problem, for a reply that isn't JSON.
    pub fn lines(&self) -> String {
        let line = |problem: &Problem| format!("{} {}", problem.at, problem.what);
        let lines: Vec<_> = self.problems.iter().map(line).collect();
        lines.join("; ").trim().to_owned()
    }
}

impl About {
    pub fn new(fact: &FactRef) -> Self {
        Self {
            fact: fact.key().as_str(),
            of: fact.subject().to_string(),
        }
    }
}

impl Gap {
    pub fn new(gap: &engine::Gap) -> Self {
        let About { fact, of } = About::new(&gap.fact);
        Self {
            fact,
            of,
            reason: gap.reason,
            effect: match gap.effect {
                Effect::MayOverpay => GapEffect::MayOverpay,
                Effect::MayUnderpay => GapEffect::MayUnderpay,
                Effect::Unclear => GapEffect::Unclear,
            },
        }
    }
}

impl From<Kind> for AnswerKind {
    fn from(kind: Kind) -> Self {
        match kind {
            Kind::Money => Self::Money,
            Kind::Rate => Self::Rate,
            Kind::Bool => Self::YesNo,
            Kind::Count => Self::Count,
            Kind::Date => Self::Date,
            Kind::Text => Self::Text,
            Kind::Id => Self::Id,
            Kind::Code(_) => Self::Code,
        }
    }
}
