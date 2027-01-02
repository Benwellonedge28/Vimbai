//! The kinds of fact a producer can state. A fact is an input to accounting, never a posting command; its kind says what
//! was observed, and the treatment is chosen later from its substance and the policy in force.

pub mod adjustment;
pub mod noncash_event;
pub mod obligation;
pub mod payment;
pub mod purchase;
pub mod receipt;
pub mod sale;
pub mod transfer;

/// What a fact reports.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FactKind {
    Sale,
    Purchase,
    Payment,
    Receipt,
    Transfer,
    Obligation,
    NoncashEvent,
    Adjustment,
    /// A kind this engine was built without; kept by its semantic identifier.
    Other(String),
}

impl FactKind {
    pub fn parse(name: &str) -> FactKind {
        match name {
            "sale" => FactKind::Sale,
            "purchase" => FactKind::Purchase,
            "payment" => FactKind::Payment,
            "receipt" => FactKind::Receipt,
            "transfer" => FactKind::Transfer,
            "obligation" => FactKind::Obligation,
            "noncash_event" => FactKind::NoncashEvent,
            "adjustment" => FactKind::Adjustment,
            other => FactKind::Other(other.to_owned()),
        }
    }

    pub fn name(&self) -> &str {
        match self {
            FactKind::Sale => "sale",
            FactKind::Purchase => "purchase",
            FactKind::Payment => "payment",
            FactKind::Receipt => "receipt",
            FactKind::Transfer => "transfer",
            FactKind::Obligation => "obligation",
            FactKind::NoncashEvent => "noncash_event",
            FactKind::Adjustment => "adjustment",
            FactKind::Other(name) => name,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_kind_is_kept_by_its_name() {
        assert_eq!(
            FactKind::parse("harvest"),
            FactKind::Other("harvest".into())
        );
        assert_eq!(FactKind::parse("harvest").name(), "harvest");
        assert_eq!(FactKind::parse(FactKind::Sale.name()), FactKind::Sale);
    }
}
