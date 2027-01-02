//! How an account was classified at the time, or a later restatement marked as one, never today's classification passed off as then.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Classified {
    AtTheTime(String),
    Restated { was: String, now: String },
}
