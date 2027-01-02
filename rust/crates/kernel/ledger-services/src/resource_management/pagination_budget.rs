//! A page has its own size, apart from the whole selection.

pub fn pages(total: usize, size: usize) -> usize {
    total.div_ceil(size.max(1))
}
