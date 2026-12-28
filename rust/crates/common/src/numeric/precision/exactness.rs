//! Whether a result is the true value.

/// What may be said about a result. The function that made it decides; nothing else can raise it to `Exact`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Exactness {
    /// Nothing was lost.
    Exact,
    /// Digits were dropped by a rounding the caller named, and what was dropped is known exactly.
    Rounded,
    /// Worked out by a method that comes close. The true value lies between stated bounds.
    Approximate,
}

impl Exactness {
    pub fn is_exact(self) -> bool {
        self == Exactness::Exact
    }

    /// What can be said of a result made from two others: no more than of the weaker one.
    pub fn and(self, other: Exactness) -> Exactness {
        match (self, other) {
            (Exactness::Exact, kept) | (kept, Exactness::Exact) => kept,
            (Exactness::Approximate, _) | (_, Exactness::Approximate) => Exactness::Approximate,
            (Exactness::Rounded, Exactness::Rounded) => Exactness::Rounded,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Exactness::{Approximate, Exact, Rounded};

    #[test]
    fn a_result_is_never_better_than_what_it_was_made_from() {
        for weaker in [Exact, Rounded, Approximate] {
            assert_eq!(Exact.and(weaker), weaker);
            assert_eq!(weaker.and(Exact), weaker);
            assert_eq!(Approximate.and(weaker), Approximate);
        }
        assert_eq!(Rounded.and(Approximate), Approximate);
        assert!(Exact.is_exact() && !Rounded.is_exact() && !Approximate.is_exact());
    }
}
