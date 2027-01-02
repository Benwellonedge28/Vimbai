//! A document's history read for the caller's Book only, as recorded.

use crate::lifecycle::history::event::Event;

pub fn of_book<'a>(book: &str, document_book: &str, events: &'a [Event]) -> Option<&'a [Event]> {
    (book == document_book).then_some(events)
}
