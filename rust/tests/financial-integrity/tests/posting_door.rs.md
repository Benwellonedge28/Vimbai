# tests/posting_door.rs

## As built, 2027-01-01

The ledger's one door to posting (`vimbai_ledger_core::posting::validate_posting`), proven from outside the kernel as P17 of the roadmap
asks: an unbalanced entry and one with a digit past six decimal places are refused; an entry changed after it was posted breaks the format 1
chain at its own place; the same operation sent twice is posted once and other content under it is refused; and a thousand entries with
thirty-digit amounts link and verify from the Book's genesis.
