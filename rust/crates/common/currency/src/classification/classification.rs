//! The kinds.

/// What a code stands for. This is not an accounting treatment and not a statement about legal tender.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CurrencyClass {
    /// Money issued by a state or a union of states.
    Official,
    /// Money that a Book, a community or an organisation defines for itself.
    Custom,
    /// Money that a group of people keeps among themselves.
    Community,
    /// Entries on a network. It is not taken for cash or legal tender, and not for ordinary money.
    Digital,
    /// A unit that values are stated in but nobody pays with.
    AccountingUnit,
    PreciousMetal,
    /// Set aside: for testing, or to say that there is no currency.
    Reserved,
}

impl CurrencyClass {
    /// Whether a price may be stated in it without anything more being said.
    pub fn is_ordinary_money(self) -> bool {
        matches!(self, Self::Official | Self::Custom | Self::Community)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Official => "official",
            Self::Custom => "custom",
            Self::Community => "community",
            Self::Digital => "digital",
            Self::AccountingUnit => "accounting_unit",
            Self::PreciousMetal => "precious_metal",
            Self::Reserved => "reserved",
        }
    }
}
