//! A paged read is complete only when the last page said so.

pub fn complete(last_page_had_next: bool) -> bool {
    !last_page_had_next
}
