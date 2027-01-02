//! Going straight to one segment of an opened container, without extracting the rest.

use crate::container::reader::opening::Opened;
use crate::container::segments::validation;
use crate::errors::BookError;

pub fn segment(opened: &Opened<'_>, id: &str) -> Result<Vec<u8>, BookError> {
    let mut at = 0;
    for descriptor in &opened.manifest.segments {
        if descriptor.id == id {
            let bytes = opened
                .body
                .get(at..at + descriptor.length)
                .ok_or_else(|| BookError::IncompleteEvidence(format!("{id} is cut short.")))?;
            validation::check(descriptor, bytes)?;
            return Ok(bytes.to_vec());
        }
        at += descriptor.length;
    }
    Err(BookError::InvalidDescriptor(format!(
        "This container has no segment {id}."
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::reader::opening::open;
    use crate::container::writer::creation::sample_container;

    #[test]
    fn one_segment_is_read_on_its_own() {
        let (_, bytes) = sample_container();
        let opened = open(&bytes).unwrap();
        assert_eq!(
            segment(&opened, "ledger.records").unwrap(),
            b"{\"id\":\"e1\"}\n"
        );
        assert!(segment(&opened, "missing").is_err());
    }
}
