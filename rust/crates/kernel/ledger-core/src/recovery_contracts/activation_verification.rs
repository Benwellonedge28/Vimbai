//! Whether a restored store may start serving: the restore must be fully qualified, and a person with authority must have decided to
//! switch, now. This check answers; it never switches anything.

use crate::recovery_contracts::restoration_requirements::Restoration;

#[derive(Debug, PartialEq, Eq)]
pub enum Activation {
    MayActivate,
    RestoreNotQualified,
    NoCurrentDecision,
}

pub fn activation(restore: &Restoration, decision_is_current: bool) -> Activation {
    if !(restore.readable && restore.complete && restore.equivalent) {
        return Activation::RestoreNotQualified;
    }
    if !decision_is_current || !restore.approved_to_serve {
        return Activation::NoCurrentDecision;
    }
    Activation::MayActivate
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_good_restore_without_a_current_decision_does_not_activate() {
        let good = Restoration {
            readable: true,
            complete: true,
            equivalent: true,
            approved_to_serve: true,
        };
        assert_eq!(activation(&good, true), Activation::MayActivate);
        assert_eq!(activation(&good, false), Activation::NoCurrentDecision);
        assert_eq!(
            activation(
                &Restoration {
                    equivalent: false,
                    ..good
                },
                true
            ),
            Activation::RestoreNotQualified
        );
    }
}
