#![forbid(unsafe_code)]

use std::num::NonZeroUsize;

use vimbai_service_security::resource_security::pagination::PageBudget;

#[test]
fn page_budget_reserves_exactly_one_probe_row() {
    let maximum = NonZeroUsize::new(4).unwrap();
    let default = PageBudget::from_request(None, maximum).unwrap();
    assert_eq!(default.size(), 4);
    assert_eq!(default.probe().unwrap(), 5);

    let page = PageBudget::from_request(Some(1), maximum).unwrap();
    assert_eq!(page.size(), 1);
    assert_eq!(page.probe().unwrap(), 2);
}

#[test]
fn page_budget_refuses_invalid_requests_and_provider_overflow() {
    let maximum = NonZeroUsize::new(4).unwrap();
    assert!(PageBudget::from_request(Some(0), maximum).is_err());
    assert!(PageBudget::from_request(Some(5), maximum).is_err());
    assert!(PageBudget::from_request(None, NonZeroUsize::new(usize::MAX).unwrap()).is_err());
}
