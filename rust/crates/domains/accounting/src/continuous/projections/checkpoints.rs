//! Projection checkpoints: the cursor moves on only after the read-model chunk is durably visible, and a retry reuses the
//! cut it had before.

#[derive(Debug, Default)]
pub struct Cursor {
    pub position: u64,
    pub cut: Option<u64>,
}

impl Cursor {
    pub fn advance(&mut self, to: u64, chunk_visible: bool, cut: u64) -> Result<(), String> {
        if !chunk_visible {
            return Err("The chunk is not visible yet, so the cursor stays.".into());
        }
        self.cut.get_or_insert(cut);
        self.position = to;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cursor_waits_for_a_visible_chunk_and_keeps_its_cut() {
        let mut cursor = Cursor::default();
        assert!(cursor.advance(10, false, 7).is_err());
        cursor.advance(10, true, 7).unwrap();
        cursor.advance(20, true, 8).unwrap();
        assert_eq!((cursor.position, cursor.cut), (20, Some(7)));
    }
}
