//! Rotating a key: the old and new references are both recorded, with the owner's answer on whether the rotation
//! finished. An unfinished new key does not replace the old one.

pub fn key_in_use(predecessor: &str, successor: &str, rotation_finished: bool) -> String {
    if rotation_finished {
        successor
    } else {
        predecessor
    }
    .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unfinished_rotation_keeps_the_old_key() {
        assert_eq!(key_in_use("k1", "k2", false), "k1");
        assert_eq!(key_in_use("k1", "k2", true), "k2");
    }
}
