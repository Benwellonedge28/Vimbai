//! Policy inheritance: precedence is evaluated the same way every time, and a cycle or two competing sources is refused.

use std::collections::{BTreeMap, BTreeSet};

pub fn chain(parents: &BTreeMap<&str, Vec<&str>>, start: &str) -> Result<Vec<String>, String> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    let mut current = start;
    loop {
        if !seen.insert(current) {
            return Err(format!("Policy inheritance loops back to {current}."));
        }
        out.push(current.to_owned());
        match parents.get(current).map(Vec::as_slice) {
            None | Some([]) => return Ok(out),
            Some([one]) => current = one,
            Some(_) => {
                return Err(format!(
                    "{current} inherits from more than one policy source."
                ))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycles_and_competing_parents_are_refused() {
        let parents = BTreeMap::from([("book", vec!["region"]), ("region", vec!["org"])]);
        assert_eq!(
            chain(&parents, "book").unwrap(),
            vec!["book", "region", "org"]
        );
        let looped = BTreeMap::from([("a", vec!["b"]), ("b", vec!["a"])]);
        assert!(chain(&looped, "a").is_err());
        let two = BTreeMap::from([("a", vec!["b", "c"])]);
        assert!(chain(&two, "a").is_err());
    }
}
