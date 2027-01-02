//! A request's trace id beside the operation's own id. A trace is not a receipt.

pub struct Correlation {
    pub trace: String,
    pub operation: String,
}
