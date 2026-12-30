//! Saved returns: what we have been told about a household, as JSON.
//!
//! The same format is used by save files, the command, the MCP server and test cases. It holds
//! answers, choices and results worked out elsewhere. Everything else is worked out again.

mod json;
pub mod layout;
mod read;
mod schema;
#[cfg(test)]
mod tests;
mod write;

pub use json::{Json, Table};
pub use read::{Problem, Reader, Saved, read};
pub use schema::schema;
pub use write::{write, write_value};

/// The version of the format. Every release must still read files from earlier public releases.
pub const FORMAT: u32 = 1;
