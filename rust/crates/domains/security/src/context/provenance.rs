//! Identify the upstream authentication boundary that supplied the evidence.

/// A provenance label records how a trusted host obtained its facts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Provenance {
    HostedAccessToken,
    LocalAuthentication,
}
