//! A part of a year, exactly. 90 days of 360 is a quarter and not 0.25 that somebody rounded.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct YearFraction {
    above: i64,
    below: i64,
}

impl YearFraction {
    /// `below` is never nothing: it is a number of days or of periods in a year.
    pub(super) fn new(above: i64, below: i64) -> Self {
        let shared = greatest_shared(above, below).max(1);
        Self {
            above: above / shared,
            below: below / shared,
        }
    }

    pub(super) fn plus(self, other: Self) -> Self {
        let shared = greatest_shared(self.below, other.below).max(1);
        let below = self.below / shared * other.below;
        let above = self.above * (other.below / shared) + other.above * (self.below / shared);
        Self::new(above, below)
    }

    /// An amount for a year is multiplied by this first,
    pub fn numerator(self) -> i64 {
        self.above
    }

    /// and divided by this last.
    pub fn denominator(self) -> i64 {
        self.below
    }
}

fn greatest_shared(one: i64, other: i64) -> i64 {
    let (mut one, mut other) = (one, other);
    while other != 0 {
        (one, other) = (other, one % other);
    }
    one
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_of_a_year_are_added_exactly() {
        assert_eq!(YearFraction::new(90, 360), YearFraction::new(1, 4));
        let both = YearFraction::new(61, 365).plus(YearFraction::new(121, 366));
        assert_eq!((both.numerator(), both.denominator()), (66_491, 133_590));
        let nothing = YearFraction::new(0, 365);
        assert_eq!(
            nothing.plus(YearFraction::new(1, 2)),
            YearFraction::new(1, 2)
        );
    }
}
