//! Lease modifications: the approved effective revision decides whether a change of scope is a separate lease or a
//! remeasurement of this one. The original contract and its posting history stay.

#[derive(Debug, PartialEq, Eq)]
pub enum Modification {
    SeparateLease,
    Remeasure { revision: u32 },
}

pub fn treat(adds_right_of_use: bool, price_commensurate: bool, revision: u32) -> Modification {
    if adds_right_of_use && price_commensurate {
        Modification::SeparateLease
    } else {
        Modification::Remeasure { revision }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_priced_extra_floor_is_a_separate_lease() {
        assert_eq!(treat(true, true, 2), Modification::SeparateLease);
        assert_eq!(
            treat(false, false, 2),
            Modification::Remeasure { revision: 2 }
        );
    }
}
