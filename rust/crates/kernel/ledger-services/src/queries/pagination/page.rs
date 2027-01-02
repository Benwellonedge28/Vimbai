//! One page: the rows after the cursor, and a new cursor when there are more.

use crate::queries::pagination::cursor::Cursor;
use crate::queries::result::Row;

pub fn page<'a>(
    rows: &'a [Row],
    query: &str,
    cut: u64,
    after: Option<&Cursor>,
    size: usize,
) -> (Vec<&'a Row>, Option<Cursor>) {
    let rest: Vec<&Row> = rows
        .iter()
        .filter(|row| after.is_none_or(|cursor| row.key() > cursor.after))
        .collect();
    let more = rest.len() > size;
    let taken: Vec<&Row> = rest.into_iter().take(size).collect();
    let next = more.then(|| Cursor {
        query: query.to_owned(),
        cut,
        after: taken.last().map(|row| row.key()).unwrap_or_default(),
    });
    (taken, next)
}
