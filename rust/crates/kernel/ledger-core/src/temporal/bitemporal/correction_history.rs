//! A correction keeps a link to what it corrects and the two cuts it was made at. Looking back from before the correction shows the
//! original; looking back from after shows both.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Correction {
    pub corrects: String,
    pub by: String,
    pub recorded: u64,
}

/// The corrections known at `known_at`.
pub fn corrections_known<'a>(all: &'a [Correction], known_at: u64) -> Vec<&'a Correction> {
    all.iter().filter(|one| one.recorded <= known_at).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn before_the_correction_the_original_stands_alone() {
        let all = [Correction {
            corrects: "e1".into(),
            by: "e2".into(),
            recorded: 40,
        }];
        assert!(corrections_known(&all, 39).is_empty());
        assert_eq!(corrections_known(&all, 40)[0].corrects, "e1");
    }
}
