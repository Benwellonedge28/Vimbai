//! A bundle of evidence supports a claim only when every item the claim needs is there, from the right owner, for the right edition, and
//! every required result passed.

use crate::interoperability::evidence_bundle::EvidenceItem;

pub struct Needed<'a> {
    pub kind: &'a str,
    pub issuer: &'a str,
    pub edition: u32,
}

pub fn supports(bundle: &[(EvidenceItem, bool)], needed: &[Needed<'_>]) -> Result<(), Vec<String>> {
    let missing: Vec<String> = needed
        .iter()
        .filter(|want| {
            !bundle.iter().any(|(item, passed)| {
                *passed
                    && item.kind == want.kind
                    && item.issuer == want.issuer
                    && item.edition == want.edition
            })
        })
        .map(|want| want.kind.to_owned())
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(missing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_needed_item_that_failed_or_is_absent_leaves_the_claim_unsupported() {
        let item = |kind: &str| EvidenceItem {
            kind: kind.into(),
            issuer: "ledger".into(),
            book: "b".into(),
            edition: 1,
        };
        let bundle = vec![(item("chain-walk"), true), (item("balances"), false)];
        let needed = [
            Needed {
                kind: "chain-walk",
                issuer: "ledger",
                edition: 1,
            },
            Needed {
                kind: "balances",
                issuer: "ledger",
                edition: 1,
            },
        ];
        assert_eq!(supports(&bundle, &needed), Err(vec!["balances".to_owned()]));
        assert!(supports(&bundle, &needed[..1]).is_ok());
    }
}
