//! What a commit writes: the entries, which never change again, and the pointers that do, such as a Book's tip. Both go in one commit,
//! or the pointers are named as needing repair; a subset is never taken for the whole.

#[derive(Debug, PartialEq, Eq)]
pub struct WriteSet {
    pub records: Vec<String>,
    pub pointers: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Written {
    Whole,
    PointersNeedRepair(Vec<String>),
    RecordsMissing(Vec<String>),
}

pub fn written(planned: &WriteSet, records_done: &[String], pointers_done: &[String]) -> Written {
    let records_missing: Vec<String> = planned
        .records
        .iter()
        .filter(|one| !records_done.contains(one))
        .cloned()
        .collect();
    if !records_missing.is_empty() {
        return Written::RecordsMissing(records_missing);
    }
    let pointers_missing: Vec<String> = planned
        .pointers
        .iter()
        .filter(|one| !pointers_done.contains(one))
        .cloned()
        .collect();
    if pointers_missing.is_empty() {
        Written::Whole
    } else {
        Written::PointersNeedRepair(pointers_missing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_written_without_moving_the_tip_leave_the_tip_needing_repair() {
        let plan = WriteSet {
            records: vec!["e1".into()],
            pointers: vec!["tip".into()],
        };
        assert_eq!(
            written(&plan, &["e1".into()], &["tip".into()]),
            Written::Whole
        );
        assert_eq!(
            written(&plan, &["e1".into()], &[]),
            Written::PointersNeedRepair(vec!["tip".into()])
        );
        assert_eq!(
            written(&plan, &[], &["tip".into()]),
            Written::RecordsMissing(vec!["e1".into()])
        );
    }
}
