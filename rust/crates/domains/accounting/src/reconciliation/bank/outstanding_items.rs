//! Outstanding items: unmatched outgoing payments are classed apart from disputed or reversed ones, and keep their original
//! dates.

#[derive(Debug, PartialEq, Eq)]
pub enum Outstanding {
    NotYetPresented { since: String },
    Disputed,
    Reversed,
}

pub fn classify(issued_on: &str, disputed: bool, reversed: bool) -> Outstanding {
    if reversed {
        Outstanding::Reversed
    } else if disputed {
        Outstanding::Disputed
    } else {
        Outstanding::NotYetPresented {
            since: issued_on.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outstanding_cheques_keep_their_date() {
        assert_eq!(
            classify("2027-01-28", false, false),
            Outstanding::NotYetPresented {
                since: "2027-01-28".into()
            }
        );
        assert_eq!(classify("2027-01-28", true, false), Outstanding::Disputed);
    }
}
