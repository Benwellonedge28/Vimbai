//! A history read a page at a time at one cut; the next page is read at the same cut, not at the newest.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cursor {
    pub cut: String,
    pub after_position: u64,
}

pub fn page<T: Clone>(
    items: &[(u64, T)],
    cursor: &Cursor,
    size: usize,
) -> (Vec<T>, Option<Cursor>) {
    let rest: Vec<&(u64, T)> = items
        .iter()
        .filter(|(position, _)| *position > cursor.after_position)
        .collect();
    let taken: Vec<T> = rest
        .iter()
        .take(size)
        .map(|(_, item)| item.clone())
        .collect();
    let next = (rest.len() > size).then(|| Cursor {
        cut: cursor.cut.clone(),
        after_position: rest[size - 1].0,
    });
    (taken, next)
}
