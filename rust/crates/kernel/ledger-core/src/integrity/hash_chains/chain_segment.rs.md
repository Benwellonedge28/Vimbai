# src/integrity/hash_chains/chain_segment.rs

## As built, 2027-01-01

A run of a Book's history that starts where a trusted point left off: its first entry follows the anchor, and each entry follows the one before. A segment is checked without the history before the anchor.

| Rule | Where it is tested |
| --- | --- |
| A segment after a trusted point checks on its own | `a_segment_after_a_trusted_point_checks_on_its_own` in this file |
