//! Opening, movement and closing of one trial balance come from one read of the journal, at one cut. Columns read at two are not put
//! side by side.

pub use crate::balances::snapshot_binding::one_cut;
