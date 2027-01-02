#![forbid(unsafe_code)]
//! Verifying a container end to end; a truncated copy must fail before the sound one is timed.

mod support;

use vimbai_books::foundation::book_type::BookTypeId;
use vimbai_books::verification::report::verify;

fn main() {
    let (_, bytes) = support::fixtures::container(
        "b",
        support::fixtures::profile(BookTypeId::Community),
        &[("ledger", support::fixtures::journal("b", "u", 200))],
        200,
    );
    assert_eq!(verify(&bytes)["trust"], "verified");
    assert_ne!(verify(&bytes[..bytes.len() - 10])["trust"], "verified");
    support::time("verify a 200-record container", 500, || verify(&bytes));
}
