//! How the weeks of a year are shared out over its periods.

/// Each has 52 weeks. A 53rd week goes to one of the periods, which the rule of the year names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weeks {
    FourFourFive,
    FourFiveFour,
    FiveFourFour,
    /// Thirteen periods of four weeks.
    Thirteen,
}

impl Weeks {
    pub(crate) fn of_periods(self) -> &'static [i64] {
        match self {
            Self::FourFourFive => &[4, 4, 5, 4, 4, 5, 4, 4, 5, 4, 4, 5],
            Self::FourFiveFour => &[4, 5, 4, 4, 5, 4, 4, 5, 4, 4, 5, 4],
            Self::FiveFourFour => &[5, 4, 4, 5, 4, 4, 5, 4, 4, 5, 4, 4],
            Self::Thirteen => &[4; 13],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shape_has_52_weeks() {
        for shape in [
            Weeks::FourFourFive,
            Weeks::FourFiveFour,
            Weeks::FiveFourFour,
            Weeks::Thirteen,
        ] {
            assert_eq!(shape.of_periods().iter().sum::<i64>(), 52, "{shape:?}");
        }
    }
}
