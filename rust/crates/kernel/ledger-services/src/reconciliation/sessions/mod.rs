//! A reconciliation kept as a session: started once per request, moved on by checkpoints, finished only when every range is examined,
//! and its history kept.

pub mod checkpoint;
pub mod completion;
pub mod history;
pub mod initiation;
pub mod progress;
