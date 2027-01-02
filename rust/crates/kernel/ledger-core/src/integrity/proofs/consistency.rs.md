# src/integrity/proofs/consistency.rs

## As built, 2027-01-01

A consistency proof: that a tree of m leaves is the first m leaves of a tree of n, so nothing before m was changed or removed. The proof follows RFC 6962 and is checked as RFC 9162 describes; its format version must be approved before it is read.

| Rule | Where it is tested |
| --- | --- |
| Every earlier tree up to twenty is shown consistent and a changed one is not | `every_earlier_tree_up_to_twenty_is_shown_consistent_and_a_changed_one_is_not` in this file |
