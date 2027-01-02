//! Where each part of a container starts and how long it is, so a reader can go straight to a part.

use crate::errors::BookError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offset {
    pub part: String,
    pub start: usize,
    pub length: usize,
}

/// Offsets for parts laid out one after another from `start`.
pub fn lay_out(start: usize, parts: &[(&str, usize)]) -> Vec<Offset> {
    let mut at = start;
    parts
        .iter()
        .map(|(part, length)| {
            let offset = Offset {
                part: (*part).to_owned(),
                start: at,
                length: *length,
            };
            at += length;
            offset
        })
        .collect()
}

/// The bytes of one part, refusing an offset past the end.
pub fn slice<'a>(bytes: &'a [u8], offset: &Offset) -> Result<&'a [u8], BookError> {
    bytes
        .get(offset.start..offset.start + offset.length)
        .ok_or_else(|| {
            BookError::IncompleteEvidence(format!(
                "{} runs past the end of the container.",
                offset.part
            ))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_follow_each_other_and_overruns_are_refused() {
        let offsets = lay_out(10, &[("a", 3), ("b", 2)]);
        assert_eq!(offsets[1].start, 13);
        let bytes = vec![0u8; 14];
        assert!(slice(&bytes, &offsets[0]).is_ok());
        assert!(slice(&bytes, &offsets[1]).is_err());
    }
}
