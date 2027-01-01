# src/canonicalisation/transaction_encoding.rs

## As built, 2027-01-01

A transaction under format 1: the operation that asked for it, the entries it is made of, and the editions it relied on. Header: 1 purpose, 2 format, 3 digest algorithm, 4 scope, 5 operation, 6 the entries (each under field 0, in order), 7 preconditions (1 record, 2 edition, in key order).

| Rule | Where it is tested |
| --- | --- |
| A transaction commits its entries in order and what it relied on | `a_transaction_commits_its_entries_in_order_and_what_it_relied_on` in this file |
