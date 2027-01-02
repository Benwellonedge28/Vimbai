//! The newest version both sides speak, or a refusal. There is no silent fall back to an older one.

pub fn agree(ours: &[u64], theirs: &[u64]) -> Option<u64> {
    ours.iter()
        .filter(|version| theirs.contains(version))
        .max()
        .copied()
}
