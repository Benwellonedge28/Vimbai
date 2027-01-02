//! The owners a capability needs. If one is missing, the capability is unavailable; it is not switched on regardless.

use super::availability::Availability;
use super::definition::Definition;

pub fn check(definition: &Definition, reachable: &[&str]) -> Availability {
    match definition
        .depends_on
        .iter()
        .find(|owner| !reachable.contains(&owner.as_str()))
    {
        Some(missing) => Availability::ServiceUnavailable(format!(
            "{} needs {missing}, which is not available.",
            definition.id.name
        )),
        None => Availability::Available,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capabilities::definition::CapabilityId;

    #[test]
    fn a_missing_owner_makes_it_unavailable() {
        let definition = Definition {
            id: CapabilityId::new("payroll", 1),
            owner_supports: true,
            offered_to: vec![],
            depends_on: vec!["tax".into()],
            paid: false,
        };
        assert_eq!(check(&definition, &["tax"]), Availability::Available);
        assert_eq!(check(&definition, &[]).code(), "service_unavailable");
    }
}
