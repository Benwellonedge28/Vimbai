//! Where a recovery stops: the last entry it could verify. Everything after it is unverified until shown otherwise, and is never
//! reported as recovered.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Boundary {
    pub verified_through: u64,
    pub held: u64,
}

impl Boundary {
    pub fn unverified(&self) -> u64 {
        self.held.saturating_sub(self.verified_through)
    }

    pub fn fully_recovered(&self) -> bool {
        self.unverified() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_past_the_last_verified_one_are_not_recovered() {
        let partial = Boundary {
            verified_through: 90,
            held: 100,
        };
        assert_eq!(partial.unverified(), 10);
        assert!(!partial.fully_recovered());
        assert!(Boundary {
            verified_through: 100,
            held: 100
        }
        .fully_recovered());
    }
}
