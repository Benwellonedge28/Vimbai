//! Made-up identities from a seed: the same seed gives the same set every time, so a failing test can be run again exactly. Nothing here
//! is a real record.

pub fn ids(seed: u64, count: usize) -> Vec<String> {
    let mut state = seed;
    (0..count)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            format!("gen-{:016x}", state)
        })
        .collect()
}
