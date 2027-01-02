//! Repurchasing shares: the approved acquisition, any liability, the settlement and the exact effects are separate. The
//! register is never changed automatically; a notice for four units with nothing observed stays a notice.

#[derive(Debug, Default)]
pub struct Repurchase {
    pub approved: bool,
    pub liability: bool,
    pub settled: bool,
    pub register_changed: bool,
}

pub fn outcome(repurchase: &Repurchase) -> &'static str {
    match repurchase {
        Repurchase {
            approved: true,
            settled: true,
            register_changed: true,
            ..
        } => "completed",
        Repurchase {
            approved: true,
            liability: true,
            ..
        } => "owed",
        Repurchase { approved: true, .. } => "approved",
        _ => "notice only",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_observed_is_notice_only() {
        assert_eq!(outcome(&Repurchase::default()), "notice only");
        assert_eq!(
            outcome(&Repurchase {
                approved: true,
                liability: true,
                ..Repurchase::default()
            }),
            "owed"
        );
    }
}
