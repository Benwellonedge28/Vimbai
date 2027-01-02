# src/integrity/merkle/root.rs

## As built, 2027-01-01

A Merkle root is only meaningful with the number of leaves it covers, the Book it is for and the profile it was built under. A root given without its size is not accepted, and two roots are compared only under one profile and Book.

| Rule | Where it is tested |
| --- | --- |
| A root needs its size and a known profile and compares only within one book | `a_root_needs_its_size_and_a_known_profile_and_compares_only_within_one_book` in this file |
