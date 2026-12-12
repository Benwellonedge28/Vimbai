//! Network evidence supplied by the authenticated transport boundary.

use std::net::IpAddr;

#[derive(Clone, Copy, Eq, PartialEq)]
pub struct NetworkEvidence(IpAddr);

impl NetworkEvidence {
    /// Use a direct peer address or a client address authenticated by a trusted ingress.
    pub fn from_trusted_transport(address: IpAddr) -> Self {
        Self(address)
    }

    pub fn address(self) -> IpAddr {
        self.0
    }
}
