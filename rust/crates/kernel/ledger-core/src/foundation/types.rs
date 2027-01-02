//! The ledger's own words for a figure that may not be known, and for a name that means something only inside its namespace. Money
//! and dates are Common's; nothing here makes a second kind of either.

use vimbai_common::Money;

/// A figure as the ledger holds it: known (zero included), not given, held back from this reader, or not known to anyone. Absent and
/// zero are different facts, and neither is ever read as the other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Figure {
    Known(Money),
    Absent,
    Withheld,
    Unknown,
}

impl Figure {
    /// The amount, only when it is known.
    pub fn known(&self) -> Option<&Money> {
        match self {
            Self::Known(amount) => Some(amount),
            _ => None,
        }
    }

    /// How it is written where it is kept: the amount's text, or a word that no amount can be.
    pub fn written(&self) -> String {
        match self {
            Self::Known(amount) => amount.to_fixed(6),
            Self::Absent => "absent".to_owned(),
            Self::Withheld => "withheld".to_owned(),
            Self::Unknown => "unknown".to_owned(),
        }
    }

    /// The figure back from how it was written. Text that is neither an amount nor one of the three words is refused, never zero.
    pub fn read(text: &str) -> Option<Self> {
        match text {
            "absent" => Some(Self::Absent),
            "withheld" => Some(Self::Withheld),
            "unknown" => Some(Self::Unknown),
            said => Money::parse(said).ok().map(Self::Known),
        }
    }
}

/// A name together with the namespace it was issued in. Two names that print the same in different namespaces are different names.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Namespaced {
    pub namespace: String,
    pub name: String,
}

impl Namespaced {
    pub fn new(namespace: &str, name: &str) -> Self {
        Self {
            namespace: namespace.to_owned(),
            name: name.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_absent_withheld_and_unknown_stay_four_different_facts() {
        let all = [
            Figure::Known(Money::zero()),
            Figure::Absent,
            Figure::Withheld,
            Figure::Unknown,
        ];
        for one in &all {
            assert_eq!(Figure::read(&one.written()).as_ref(), Some(one));
        }
        for (at, one) in all.iter().enumerate() {
            for other in &all[at + 1..] {
                assert_ne!(one, other);
            }
        }
        assert_eq!(Figure::Absent.known(), None);
        assert_eq!(Figure::read("nothing"), None);
    }

    #[test]
    fn the_same_name_in_two_namespaces_is_two_names() {
        let first = Namespaced::new("N1", "A");
        let second = Namespaced::new("N2", "A");
        assert_ne!(first, second);
        assert_eq!(first, Namespaced::new("N1", "A"));
    }
}
