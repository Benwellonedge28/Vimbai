//! Two Books both called Shop: a restore report that holds one of them names the other as missing, by id.

use std::collections::BTreeSet;

use vimbai_books::recovery::incomplete_container::assess;

#[test]
fn two_books_named_shop_are_told_apart() {
    let named: BTreeSet<String> = ["book-shop-1".into(), "book-shop-2".into()].into();
    let restored: BTreeSet<String> = ["book-shop-1".into()].into();
    let (complete, missing) = assess(&named, &restored);
    assert!(!complete);
    assert_eq!(missing, ["book-shop-2"]);
}
