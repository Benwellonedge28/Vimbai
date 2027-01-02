//! Words every kernel contract shares: how much of its input a check covered. Coverage is reported beside a result and never turns a
//! partial check into a whole one.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coverage {
    /// Every record given was checked.
    Complete { records: u64 },
    /// The check stopped after `checked` of `of` records, for the reason given by its error.
    Partial { checked: u64, of: u64 },
}

impl Coverage {
    pub fn of(checked: u64, of: u64) -> Self {
        if checked >= of {
            Self::Complete { records: of }
        } else {
            Self::Partial { checked, of }
        }
    }

    pub fn is_complete(self) -> bool {
        matches!(self, Self::Complete { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nine_of_ten_is_partial_and_ten_of_ten_is_complete() {
        assert!(!Coverage::of(9, 10).is_complete());
        assert!(Coverage::of(10, 10).is_complete());
        assert_eq!(Coverage::of(0, 0), Coverage::Complete { records: 0 });
    }
}
