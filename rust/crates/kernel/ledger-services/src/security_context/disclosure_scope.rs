//! What may be shown, and a count of what was held back, without saying what it was.

pub fn disclose<T: Clone>(items: &[T], may_show: impl Fn(&T) -> bool) -> (Vec<T>, usize) {
    let shown: Vec<T> = items
        .iter()
        .filter(|item| may_show(item))
        .cloned()
        .collect();
    let held = items.len() - shown.len();
    (shown, held)
}
