//! A restore is judged in steps kept apart: the records can be read, all of them came back, they mean the same as before, and someone
//! approved serving from them. Each step is its own answer.

#[derive(Debug, PartialEq, Eq)]
pub struct Restoration {
    pub readable: bool,
    pub complete: bool,
    pub equivalent: bool,
    pub approved_to_serve: bool,
}

impl Restoration {
    pub fn may_serve(&self) -> bool {
        self.readable && self.complete && self.equivalent && self.approved_to_serve
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readable_records_with_a_missing_mapping_are_not_served() {
        let restored = Restoration {
            readable: true,
            complete: true,
            equivalent: false,
            approved_to_serve: false,
        };
        assert!(restored.readable);
        assert!(!restored.may_serve());
        assert!(Restoration {
            equivalent: true,
            approved_to_serve: true,
            ..restored
        }
        .may_serve());
    }
}
