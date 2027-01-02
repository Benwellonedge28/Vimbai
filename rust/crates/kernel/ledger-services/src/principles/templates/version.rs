//! The edition of the templates this build ships, and the schema they are written in. An edition, once issued, is not changed; a new
//! one is issued instead, so a draft made from an older one can still say what it was made from.

pub const EDITION: u32 = 1;
pub const SCHEMA: u32 = 1;

pub fn supported(edition: u32) -> bool {
    edition == EDITION
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_issued_edition_is_supported() {
        assert!(supported(1));
        assert!(!supported(2));
    }
}
