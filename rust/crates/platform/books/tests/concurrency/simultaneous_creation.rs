//! Two Books created at the same moment with the same name and different types, and one request retried: exactly two
//! Books, each with its own owner.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::thread;

use vimbai_books::contracts::book_repository::{create_and_confirm, BookRepository, StoredBook};
use vimbai_books::contracts::Outcome;
use vimbai_books::foundation::identity::BookId;

#[derive(Default)]
struct Memory(BTreeMap<BookId, StoredBook>);

impl BookRepository for Memory {
    fn create(&mut self, book: &StoredBook) -> Outcome<()> {
        match self.0.get(&book.id) {
            Some(existing) if existing != book => {
                Outcome::Unqualified("another Book has this id".into())
            }
            _ => {
                self.0.insert(book.id.clone(), book.clone());
                Outcome::Qualified(())
            }
        }
    }
    fn find(&self, id: &BookId) -> Option<StoredBook> {
        self.0.get(id).cloned()
    }
}

#[test]
fn a_retry_makes_no_third_book() {
    let store = Arc::new(Mutex::new(Memory::default()));
    let requests = [
        ("op-hustle", "rudo"),
        ("op-household", "tariro"),
        ("op-hustle", "rudo"),
    ];
    let handles: Vec<_> = requests
        .into_iter()
        .map(|(operation, owner)| {
            let store = Arc::clone(&store);
            thread::spawn(move || {
                let book = StoredBook {
                    id: BookId::parse(operation).unwrap(),
                    owner: owner.into(),
                    source_edition: 1,
                };
                create_and_confirm(&mut *store.lock().unwrap(), &book).unwrap();
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    let store = store.lock().unwrap();
    assert_eq!(store.0.len(), 2);
    assert_eq!(
        store.0[&BookId::parse("op-household").unwrap()].owner,
        "tariro"
    );
}
