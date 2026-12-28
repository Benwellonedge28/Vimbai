//! Answering which place is meant, and which places apply on a day. When two could be meant, both come back and none is chosen.

mod code_resolution;
mod name_resolution;
mod resolution_result;
mod resolver;

pub use code_resolution::{resolve_code, CodeQuery};
pub use name_resolution::{find_by_name, NameMatches};
pub use resolution_result::{Candidate, Resolution};
pub use resolver::{applicable, PlaceOnDay};
