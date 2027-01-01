//! When the thing itself happened, as its source says, with the offset it was given in. It is kept as provenance and is not when the
//! ledger recorded it.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceTime {
    /// As the source gave it, such as `2027-01-01T14:00:00+02:00`.
    pub said: String,
}

impl SourceTime {
    /// The offset the source gave, such as `+02:00`, or `Z`.
    pub fn offset(&self) -> Option<&str> {
        let text = self.said.as_str();
        if text.ends_with('Z') {
            return Some("Z");
        }
        if !text.contains('T') {
            return None;
        }
        let tail = text.get(text.len().checked_sub(6)?..)?;
        let bytes = tail.as_bytes();
        let shaped = matches!(bytes[0], b'+' | b'-')
            && bytes[3] == b':'
            && [1, 2, 4, 5].iter().all(|at| bytes[*at].is_ascii_digit());
        shaped.then_some(tail)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sources_own_offset_is_kept() {
        assert_eq!(
            SourceTime {
                said: "2027-01-01T14:00:00+02:00".into()
            }
            .offset(),
            Some("+02:00")
        );
        assert_eq!(
            SourceTime {
                said: "2027-01-01T12:00:00Z".into()
            }
            .offset(),
            Some("Z")
        );
        assert_eq!(
            SourceTime {
                said: "2027-01-01".into()
            }
            .offset(),
            None
        );
    }
}
