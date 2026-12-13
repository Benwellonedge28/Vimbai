//! Maintain stable simulation reason codes independently of compatibility wording.

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum SimulationReason {
    NoPolicy,
    RequiredRoleMissing,
    ClearanceInsufficient,
    MfaRequired,
    AddressOutsidePolicy,
}

impl SimulationReason {
    pub(crate) fn message(self) -> &'static str {
        match self {
            Self::NoPolicy => "No policy found for resource",
            Self::RequiredRoleMissing => "Missing required role",
            Self::ClearanceInsufficient => "Insufficient clearance",
            Self::MfaRequired => "MFA required but not verified",
            Self::AddressOutsidePolicy => "IP not in whitelist",
        }
    }
}
