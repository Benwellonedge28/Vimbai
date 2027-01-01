//! The field numbers of each format 1 record, fixed: each number used once, in rising order. Changing one is a new format.

pub const HEADER: [u16; 7] = [1, 2, 3, 4, 5, 6, 7];
pub const ENTRY: [u16; 11] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
pub const LINE: [u16; 7] = [1, 2, 3, 4, 5, 6, 7];
pub const CHECKPOINT: [u16; 6] = [1, 2, 3, 4, 5, 6];

/// Each number once, rising, none zero (zero marks a list item).
pub fn well_numbered(fields: &[u16]) -> bool {
    fields.first().is_some_and(|first| *first > 0)
        && fields.windows(2).all(|pair| pair[0] < pair[1])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_format_one_record_is_numbered_once_each_rising_from_one() {
        for fields in [&HEADER[..], &ENTRY[..], &LINE[..], &CHECKPOINT[..]] {
            assert!(well_numbered(fields));
        }
        assert!(!well_numbered(&[1, 1, 2]));
        assert!(!well_numbered(&[0, 1]));
    }
}
