//! Distributions: the declaration, the liability, the verified settlement and the committed accounting effect are separate.

#[derive(Debug, Default)]
pub struct Distribution {
    pub declared: bool,
    pub liability: bool,
    pub settlement_verified: bool,
    pub effect_committed: bool,
}

pub fn stage(distribution: &Distribution) -> &'static str {
    match distribution {
        Distribution {
            settlement_verified: true,
            effect_committed: true,
            ..
        } => "settled",
        Distribution {
            liability: true, ..
        } => "payable",
        Distribution { declared: true, .. } => "declared",
        _ => "none",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_liability_is_not_a_payment() {
        assert_eq!(
            stage(&Distribution {
                declared: true,
                liability: true,
                ..Distribution::default()
            }),
            "payable"
        );
        assert_eq!(
            stage(&Distribution {
                declared: true,
                liability: true,
                settlement_verified: true,
                effect_committed: true
            }),
            "settled"
        );
    }
}
