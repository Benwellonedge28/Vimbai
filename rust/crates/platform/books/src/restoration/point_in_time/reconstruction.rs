//! Rebuilding a Book at a cut by applying the resolved chain in order. Each link's records replace earlier ones with the
//! same id; later links never reach past the cut.

use std::collections::BTreeMap;

pub fn rebuild(links: &[BTreeMap<String, String>]) -> BTreeMap<String, String> {
    let mut state = BTreeMap::new();
    for link in links {
        for (id, value) in link {
            state.insert(id.clone(), value.clone());
        }
    }
    state
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn later_links_replace_earlier_records() {
        let full: BTreeMap<String, String> =
            [("a".into(), "1".into()), ("b".into(), "1".into())].into();
        let increment: BTreeMap<String, String> = [("a".into(), "2".into())].into();
        let rebuilt = rebuild(&[full, increment]);
        assert_eq!(rebuilt["a"], "2");
        assert_eq!(rebuilt["b"], "1");
    }
}
