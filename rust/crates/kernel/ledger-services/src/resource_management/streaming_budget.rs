//! Rows sent and rows acknowledged counted apart; sending waits when too many are unacknowledged.

pub fn may_send(sent: usize, acknowledged: usize, window: usize) -> bool {
    sent - acknowledged < window
}
