//! Slowing a sender down when the receiver is full. Work is accepted only while there is room, and an acknowledgement
//! that a message was received says nothing about whether it was applied.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Admission {
    Accepted,
    Wait,
}

pub fn admit(in_flight: usize, window: usize) -> Admission {
    if in_flight < window {
        Admission::Accepted
    } else {
        Admission::Wait
    }
}

/// Whether a transport acknowledgement proves the work was applied. It does not.
pub fn ack_proves_applied() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_window_makes_the_sender_wait() {
        assert_eq!(admit(3, 4), Admission::Accepted);
        assert_eq!(admit(4, 4), Admission::Wait);
        assert!(!ack_proves_applied());
    }
}
