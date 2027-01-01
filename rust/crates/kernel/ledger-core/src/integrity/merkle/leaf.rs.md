# src/integrity/merkle/leaf.rs

## As built, 2027-01-01

A Merkle leaf under RFC 6962: SHA-256 of the byte 0x00 followed by the leaf data, here an entry's 32-byte commitment.

| Rule | Where it is tested |
| --- | --- |
| An empty leaf matches rfc 6962 | `an_empty_leaf_matches_rfc_6962` in this file |
