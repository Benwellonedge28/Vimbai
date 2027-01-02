//! Two older members both labelled Member, with different record ids, stay two members.

use std::collections::{BTreeMap, BTreeSet};

use vimbai_books::compatibility::legacy_membership::crossed;

#[test]
fn members_with_the_same_label_stay_distinct() {
    let members: BTreeMap<String, BTreeSet<(String, String)>> = [(
        "b".to_string(),
        [
            ("m-1".to_string(), "Member".to_string()),
            ("m-2".to_string(), "Member".to_string()),
        ]
        .into(),
    )]
    .into();
    assert_eq!(members["b"].len(), 2);
    let one_lost: BTreeMap<String, BTreeSet<(String, String)>> = [(
        "b".to_string(),
        [("m-1".to_string(), "Member".to_string())].into(),
    )]
    .into();
    assert_eq!(crossed(&members, &one_lost), ["b"]);
}
