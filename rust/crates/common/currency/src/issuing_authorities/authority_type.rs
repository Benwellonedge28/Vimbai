//! The kinds of issuer.

/// What an issuer is. It says nothing about whether its money has to be accepted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AuthorityType {
    CentralBank,
    /// A public body that issues money without being a central bank, such as a currency board.
    MonetaryAuthority,
    /// A company or a bank that is not a public body.
    PrivateIssuer,
}

impl AuthorityType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CentralBank => "central_bank",
            Self::MonetaryAuthority => "monetary_authority",
            Self::PrivateIssuer => "private_issuer",
        }
    }
}
