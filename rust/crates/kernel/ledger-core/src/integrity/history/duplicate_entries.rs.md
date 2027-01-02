# src/integrity/history/duplicate_entries.rs

## As built, 2027-01-01

A history holds each entry once and each position once. An id or a position seen twice is reported with where it happened.

| Rule | Where it is tested |
| --- | --- |
| An entry held twice is found | `an_entry_held_twice_is_found` in this file |
