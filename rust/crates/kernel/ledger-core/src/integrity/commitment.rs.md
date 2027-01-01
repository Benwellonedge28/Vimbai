# src/integrity/commitment.rs

## As built, 2027-01-01

A commitment: the digest of canonical bytes together with their format, purpose and Book. Two commitments agree only when all four do; the same digest under another format or purpose is a different commitment.

| Rule | Where it is tested |
| --- | --- |
| A commitment matches its own bytes and not a changed entry | `a_commitment_matches_its_own_bytes_and_not_a_changed_entry` in this file |
