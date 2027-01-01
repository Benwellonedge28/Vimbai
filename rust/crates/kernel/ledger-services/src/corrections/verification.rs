//! A correction is qualified when it was posted and the kernel accepts it against its original.

use crate::corrections::correction_reference::CorrectionKind;
use crate::corrections::reversal_journal;
use crate::journal_read::journal_reader::JournalRecord;

pub fn qualified(
    kind: CorrectionKind,
    original: &JournalRecord,
    correction: &JournalRecord,
) -> Result<(), String> {
    if !correction.posted() {
        return Err("the correction was not posted".into());
    }
    match kind {
        CorrectionKind::Reversal => {
            let checked = reversal_journal::check(original, correction);
            if checked.valid {
                Ok(())
            } else {
                Err(format!("{:?}", checked.errors))
            }
        }
        CorrectionKind::Adjustment | CorrectionKind::Reclassification => {
            let lines: Vec<_> = correction
                .lines
                .iter()
                .map(|line| (line.debit.clone(), line.credit.clone()))
                .collect();
            let report = vimbai_ledger_core::validate_money_lines(&lines);
            if report.valid {
                Ok(())
            } else {
                Err(format!("{:?}", report.errors))
            }
        }
    }
}
