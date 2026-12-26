#![forbid(unsafe_code)]

//! Making and comparing identifiers.

mod timing;

use std::collections::BTreeSet;

use timing::{conditions, time};
use vimbai_common::foundation::Name;
use vimbai_common::primitives::identifiers::{derived_key, Identifier, Namespace};

fn main() {
    conditions("the same local keys in two Books, which have to stay different");
    let namespace = |book: &str| {
        let kind = Name::new("invoice").expect("a name");
        Namespace::within(kind, book).expect("a namespace")
    };
    let books = [namespace("book-1"), namespace("book-2")];
    for size in [10, 1_000, 10_000] {
        time("Identifier::new", size, &(2 * size), |_| {
            let mut seen = BTreeSet::new();
            for book in &books {
                for number in 0..size {
                    seen.insert(Identifier::new(book.clone(), &number.to_string())?);
                }
            }
            Ok(seen.len())
        });
        time("derived_key", size, &(2 * size), |budget| {
            let mut seen = BTreeSet::new();
            for book in &books {
                for number in 0..size {
                    seen.insert(derived_key(book, &number.to_be_bytes(), budget)?);
                }
            }
            Ok(seen.len())
        });
    }
}
