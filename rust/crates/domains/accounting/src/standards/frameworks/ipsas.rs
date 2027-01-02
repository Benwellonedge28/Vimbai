//! IPSAS: the public-sector framework and basis come from the entity and policy evidence, never from a product profile.

pub mod non_exchange_revenue;
pub mod presentation;
pub mod public_sector;

pub fn applies(
    entity_is_public_sector: bool,
    policy_selects_ipsas: bool,
    _product_profile: &str,
) -> bool {
    entity_is_public_sector && policy_selects_ipsas
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_profile_does_not_select_ipsas() {
        assert!(!applies(false, true, "government"));
        assert!(applies(true, true, "shop"));
    }
}
