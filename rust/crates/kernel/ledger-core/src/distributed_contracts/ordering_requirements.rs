//! Order exists inside one stream. Records from different streams are grouped by stream, each in its own order; no single order across
//! them is claimed.

use std::collections::BTreeMap;

use crate::transaction::ordering::StreamPosition;

pub fn by_stream(all: &[StreamPosition]) -> BTreeMap<String, Vec<u64>> {
    let mut out: BTreeMap<String, Vec<u64>> = BTreeMap::new();
    for one in all {
        out.entry(one.stream.clone()).or_default().push(one.at);
    }
    for positions in out.values_mut() {
        positions.sort_unstable();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_streams_are_kept_apart_each_in_order() {
        let at = |stream: &str, at| StreamPosition {
            stream: stream.into(),
            at,
        };
        let grouped = by_stream(&[at("S2", 2), at("S1", 1)]);
        assert_eq!(grouped.len(), 2);
        assert_eq!(grouped["S1"], vec![1]);
        assert_eq!(grouped["S2"], vec![2]);
    }
}
