//! The states and the moves between them, in the edition the service shipped with. Older words are kept as they were written.

pub const EDITION: u64 = 1;

pub const STATES: [&str; 6] = [
    "draft",
    "pending_approval",
    "approved",
    "posted",
    "cancelled",
    "archived",
];

/// What may follow each state.
pub fn allowed_from(state: &str) -> &'static [&'static str] {
    match state {
        "draft" => &["pending_approval", "cancelled"],
        "pending_approval" => &["approved", "draft", "cancelled"],
        "approved" => &["posted", "cancelled"],
        "posted" => &["archived"],
        _ => &[],
    }
}
