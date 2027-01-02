//! Agreeing which features a container will use: those both the writer and the reader know. A feature only one side
//! knows is left out, not assumed.

use std::collections::BTreeSet;

use crate::container::format::features::KNOWN;

pub fn agreed(offered: &BTreeSet<String>) -> BTreeSet<String> {
    offered
        .iter()
        .filter(|feature| KNOWN.contains(&feature.as_str()))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_feature_is_left_out() {
        let offered: BTreeSet<String> = ["chunks.v1".into(), "holograms.v1".into()].into();
        assert_eq!(agreed(&offered), ["chunks.v1".to_string()].into());
    }
}
