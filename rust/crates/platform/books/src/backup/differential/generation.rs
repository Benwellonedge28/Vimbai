//! A differential backup keeps the base and target it was made from, even after a later backup becomes the preferred
//! one.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Differential {
    pub base: String,
    pub target: String,
}

pub fn after_new_preferred(differential: &Differential, _preferred: &str) -> Differential {
    differential.clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_differential_keeps_its_own_base() {
        let made = Differential {
            base: "full-jan".into(),
            target: "snap-mar".into(),
        };
        assert_eq!(after_new_preferred(&made, "full-apr"), made);
    }
}
