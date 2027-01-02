//! Tenants are told apart by their ids. A Book in another tenant with the same name gives back neither its records nor
//! a count of them.

use vimbai_books::organisation::boundaries::same_boundary;
use vimbai_books::security::tenant_boundary::same_tenant;

#[test]
fn a_matching_name_reveals_nothing_across_tenants() {
    assert!(!same_tenant("tenant-a", "tenant-b", true));
    assert!(same_boundary(Some("tenant-a"), Some("tenant-b")).is_err());
    let refusal = same_boundary(Some("tenant-a"), Some("tenant-b")).unwrap_err();
    assert!(
        !refusal.message().chars().any(|c| c.is_ascii_digit()),
        "no counts in a refusal"
    );
}
