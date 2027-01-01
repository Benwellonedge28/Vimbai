//! A ledger streamed in bounded pieces: each piece says where to carry on, and nothing past an unread line is reported as read.

use crate::ledger_read::ledger_entry::LedgerLine;
use crate::ledger_read::pagination::after;

pub struct Pieces<'a> {
    lines: &'a [LedgerLine],
    next: Option<(String, u32)>,
    size: usize,
    done: bool,
}

pub fn pieces(lines: &[LedgerLine], size: usize) -> Pieces<'_> {
    Pieces {
        lines,
        next: None,
        size: size.max(1),
        done: false,
    }
}

impl<'a> Iterator for Pieces<'a> {
    type Item = Vec<&'a LedgerLine>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        let piece = after(
            self.lines,
            self.next
                .as_ref()
                .map(|(entry, line)| (entry.as_str(), *line)),
            self.size,
        );
        if piece.is_empty() {
            self.done = true;
            return None;
        }
        self.next = piece.last().map(|last| (last.entry.clone(), last.line));
        Some(piece)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_common::Money;

    #[test]
    fn pieces_cover_every_line_once() {
        let lines: Vec<LedgerLine> = (1..=5)
            .map(|n| LedgerLine {
                entry: format!("e{n}"),
                line: 1,
                effective: String::new(),
                account: "1".into(),
                currency: String::new(),
                debit: Money::zero(),
                credit: Money::zero(),
                description: String::new(),
            })
            .collect();
        let sizes: Vec<usize> = pieces(&lines, 2).map(|piece| piece.len()).collect();
        assert_eq!(sizes, vec![2, 2, 1]);
    }
}
