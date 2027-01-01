# src/integrity/merkle/construction.rs

## As built, 2027-01-01

Building a Merkle root from ordered leaves under RFC 6962. A tree of n leaves splits at the largest power of two below n; no leaf is duplicated to fill a level. The empty tree's root is SHA-256 of nothing.

| Rule | Where it is tested |
| --- | --- |
| The design vectors hold | `the_design_vectors_hold` in this file |
