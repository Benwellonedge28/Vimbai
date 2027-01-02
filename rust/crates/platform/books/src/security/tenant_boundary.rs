//! The tenant boundary: a Book belongs to one tenant, matched by tenant id and Book id. A display name that matches
//! another tenant's never crosses the boundary.

pub fn same_tenant(
    book_tenant_id: &str,
    asking_tenant_id: &str,
    _display_names_match: bool,
) -> bool {
    book_tenant_id == asking_tenant_id
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_matching_name_does_not_cross_tenants() {
        assert!(!same_tenant("t-1", "t-2", true));
        assert!(same_tenant("t-1", "t-1", false));
    }
}
