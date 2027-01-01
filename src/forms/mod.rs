//! Places facts on official PDF forms. Never calculates.
//!
//! Each form and year has a map and the agency's own PDF in `forms-src/`. The maps are part of the
//! library. The PDFs aren't, because they are large: the caller passes one in, and its hash proves
//! that it is the file the map was written for.
//!
//! The linter reads the maps too, without the code for PDFs.

#[cfg(all(test, feature = "pdf"))]
mod check;
#[cfg(feature = "pdf")]
mod filing;
#[cfg(feature = "pdf")]
mod form;
#[cfg_attr(
    not(feature = "pdf"),
    expect(dead_code, reason = "the linter only needs the names of facts")
)]
mod map;
#[cfg(feature = "pdf")]
mod pdf;
#[cfg(feature = "pdf")]
mod place;

#[cfg(all(test, feature = "pdf"))]
pub use check::unshown;
#[cfg(feature = "pdf")]
pub use filing::{Link, filing};
#[cfg(feature = "pdf")]
pub use form::{Form, bind, for_year};
#[cfg(all(test, feature = "pdf"))]
pub use map::FormMap;
#[cfg(all(test, feature = "pdf"))]
pub use pdf::{Put, fields, fill as fill_pdf, pages, title};
#[cfg(feature = "pdf")]
pub use place::{Detail, Filer, Placed};

macro_rules! maps {
    ($($path:literal)+) => {
        &[$(($path, include_str!(concat!("../../forms-src/", $path, ".map.json")))),+]
    };
}

/// The federal forms and then the state's, each in the order they are filed.
const MAPS: &[(&str, &str)] = maps! {
    "us/2023/f1040"
    "us/2023/f1040s1"
    "us/2023/f1040s2"
    "us/2023/f1040s3"
    "us/2023/f1040sa"
    "us/2023/f1040sb"
    "us/2023/f1040sc"
    "us/2023/f1040sd"
    "us/2023/f2441"
    "us/2023/f8863"
    "us/2023/f8880"
    "us/2023/f6251"
    "us/2023/f1040sse"
    "us/2023/f1040sei"
    "us/2023/f1040s8"
    "us/2023/f8606"
    "us/2023/f8889"
    "us/2023/f8995"
    "us/2023/f8995a"
    "us/2023/f8959"
    "us/2023/f8960"
    "us/2024/f1040"
    "us/2024/f1040s1"
    "us/2024/f1040s2"
    "us/2024/f1040s3"
    "us/2024/f1040sa"
    "us/2024/f1040sb"
    "us/2024/f1040sc"
    "us/2024/f1040sd"
    "us/2024/f2441"
    "us/2024/f8863"
    "us/2024/f8880"
    "us/2024/f6251"
    "us/2024/f1040sse"
    "us/2024/f1040sei"
    "us/2024/f1040s8"
    "us/2024/f8606"
    "us/2024/f8889"
    "us/2024/f8995"
    "us/2024/f8995a"
    "us/2024/f8959"
    "us/2024/f8960"
    "us/2025/f1040"
    "us/2025/f1040s1"
    "us/2025/f1040s1a"
    "us/2025/f1040s2"
    "us/2025/f1040s3"
    "us/2025/f1040sa"
    "us/2025/f1040sb"
    "us/2025/f1040sc"
    "us/2025/f1040sd"
    "us/2025/f2441"
    "us/2025/f8863"
    "us/2025/f8880"
    "us/2025/f6251"
    "us/2025/f1040sse"
    "us/2025/f1040sei"
    "us/2025/f1040s8"
    "us/2025/f8606"
    "us/2025/f8889"
    "us/2025/f8995"
    "us/2025/f8995a"
    "us/2025/f8959"
    "us/2025/f8960"
    "ny/2023/it201"
    "ny/2023/it112r" "ny/2023/it196"
    "ny/2023/it213" "ny/2023/it215" "ny/2023/it216"
    "ny/2023/it2"
    "ny/2023/it1099r"
    "ny/2024/it201"
    "ny/2024/it112r" "ny/2024/it196"
    "ny/2024/it213" "ny/2024/it215" "ny/2024/it216"
    "ny/2024/it2"
    "ny/2024/it1099r"
    "ny/2025/it201"
    "ny/2025/it112r" "ny/2025/it196"
    "ny/2025/it213" "ny/2025/it215" "ny/2025/it216" "ny/2025/it270"
    "ny/2025/it2"
    "ny/2025/it1099r"
    "ma/2023/form1"
    "ma/2023/schhc"
    "ma/2023/schdi"
    "ma/2023/schb"
    "ma/2023/schc"
    "ma/2023/schd"
    "ma/2023/schx"
    "ma/2023/schy"
    "ma/2023/schojc"
    "ma/2024/form1"
    "ma/2024/schhc"
    "ma/2024/schdi"
    "ma/2024/schb"
    "ma/2024/schc"
    "ma/2024/schd"
    "ma/2024/schx"
    "ma/2024/schy"
    "ma/2024/schojc"
    "ma/2025/form1"
    "ma/2025/schhc"
    "ma/2025/schdi"
    "ma/2025/schb"
    "ma/2025/schc"
    "ma/2025/schd"
    "ma/2025/schx"
    "ma/2025/schy"
    "ma/2025/schojc"
    "ma/2025/sch62wh"
};

/// The name of every fact that some form shows, or that says whether a form is needed.
#[cfg(feature = "lint")]
pub fn facts() -> Result<std::collections::BTreeSet<String>, String> {
    let mut facts = std::collections::BTreeSet::new();
    for (path, text) in MAPS {
        let map = map::FormMap::read(text).map_err(|error| format!("{path}: {error}"))?;
        facts.extend(map.facts());
    }
    Ok(facts)
}
