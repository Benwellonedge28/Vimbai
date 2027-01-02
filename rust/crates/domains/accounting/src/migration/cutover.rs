//! Migration cutover: only a reconciled, staged revision is published, with approval for the same source manifest and the
//! same target evidence cut. If any gate is unmet, the old system keeps writing.

#[derive(Debug, PartialEq, Eq)]
pub enum Writer {
    Old,
    New { revision: u32 },
}

pub fn cutover(
    revision: u32,
    gates_met: bool,
    approved_manifest: &str,
    manifest: &str,
    approved_cut: u64,
    cut: u64,
) -> Writer {
    if gates_met && approved_manifest == manifest && approved_cut == cut {
        Writer::New { revision }
    } else {
        Writer::Old
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_unmet_gate_keeps_the_old_writer() {
        assert_eq!(cutover(3, false, "m1", "m1", 90, 90), Writer::Old);
        assert_eq!(cutover(3, true, "m1", "m2", 90, 90), Writer::Old);
        assert_eq!(
            cutover(3, true, "m1", "m1", 90, 90),
            Writer::New { revision: 3 }
        );
    }
}
