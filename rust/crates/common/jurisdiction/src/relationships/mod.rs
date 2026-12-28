//! How places stand to each other: what holds what, what took over from what, what overlaps.
//!
//! One tree is not enough. A district is in a province and in a tax area that does not follow the province's border, and a country
//! is a member of a union. Each relationship has its own days and its own source.

mod relationship;
mod relationship_graph;
mod relationship_kind;

pub use relationship::Relationship;
pub use relationship_graph::{
    check_graph, holders, overlapping, predecessors, successors, Holding,
};
pub use relationship_kind::RelationshipKind;
