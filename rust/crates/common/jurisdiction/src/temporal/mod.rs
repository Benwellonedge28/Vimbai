//! When something about a place was true, and when Vimbai knew it.
//!
//! The two are kept apart. A change published on 1 March that takes effect on 1 April is not in effect on 20 March, and a register as
//! it stood on 28 February does not know it at all.

mod effective_period;
mod knowledge_time;
mod temporal_query;

pub use effective_period::EffectivePeriod;
pub use knowledge_time::KnownPeriod;
pub use temporal_query::TemporalQuery;
