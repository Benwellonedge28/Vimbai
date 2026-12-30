//! A family of events: what kind of thing happened, not how it is recorded.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum EventFamily {
    /// Something was promised, such as an order.
    Commitment,
    /// Goods or services were exchanged for something, such as a sale.
    Exchange,
    /// Something moved from one party or place to another, such as a delivery.
    Transfer,
    /// A party accepted what was delivered, or did not.
    Acceptance,
    /// Money was paid or received to settle something.
    Settlement,
}

impl EventFamily {
    pub fn name(self) -> &'static str {
        match self {
            Self::Commitment => "commitment",
            Self::Exchange => "exchange",
            Self::Transfer => "transfer",
            Self::Acceptance => "acceptance",
            Self::Settlement => "settlement",
        }
    }
}
