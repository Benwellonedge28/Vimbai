//! Determinism across the public face: amounts that arrive in any order, in any number of pages, give the same exact total, and the
//! result is read back in the order of their ids.

#![forbid(unsafe_code)]

mod support;

use support::amounts::money;
use vimbai_ledger_core::performance::deterministic_reduction::paged_total;

#[test]
fn the_same_amounts_in_another_order_or_paging_give_the_same_total_in_id_order() {
    let arrived = [("C", "3.300001"), ("A", "1.100001"), ("B", "2.200001")];
    let mut items: Vec<(String, vimbai_common::Money)> = arrived
        .iter()
        .map(|(id, text)| ((*id).to_owned(), money(text)))
        .collect();
    let (total_as_arrived, _) = paged_total(&items, 2);
    items.sort_by(|a, b| a.0.cmp(&b.0));
    let (total, order) = paged_total(&items, 1);
    assert_eq!(total, total_as_arrived);
    assert_eq!(total, money("6.600003"));
    assert_eq!(order, vec!["A", "B", "C"]);
}
