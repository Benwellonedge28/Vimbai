//! A link into another Book is followed only when the caller may read both Books; otherwise it is counted and left unnamed.

pub fn may_follow(caller_books: &[&str], from_book: &str, to_book: &str) -> bool {
    caller_books.contains(&from_book) && caller_books.contains(&to_book)
}
