//! Query cursors: bound to the scope, the exact cut, the filters and the whole stable sort tuple, all of which must match
//! when the listing resumes.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cursor {
    pub scope: String,
    pub cut: String,
    pub filters: String,
    pub sort: Vec<String>,
    pub last_key: Vec<String>,
}

pub fn resume(
    cursor: &Cursor,
    scope: &str,
    cut: &str,
    filters: &str,
    sort: &[&str],
) -> Result<Vec<String>, String> {
    let same_sort = cursor
        .sort
        .iter()
        .map(String::as_str)
        .eq(sort.iter().copied());
    if cursor.scope != scope || cursor.cut != cut || cursor.filters != filters || !same_sort {
        return Err("The cursor belongs to a different query.".into());
    }
    Ok(cursor.last_key.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_filter_invalidates_the_cursor() {
        let cursor = Cursor {
            scope: "b".into(),
            cut: "c5".into(),
            filters: "acc=bank".into(),
            sort: vec!["date".into(), "id".into()],
            last_key: vec!["2027-01-05".into(), "je-3".into()],
        };
        assert!(resume(&cursor, "b", "c5", "acc=bank", &["date", "id"]).is_ok());
        assert!(resume(&cursor, "b", "c5", "acc=sales", &["date", "id"]).is_err());
    }
}
