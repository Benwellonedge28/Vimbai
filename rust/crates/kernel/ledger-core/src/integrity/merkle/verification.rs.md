# src/integrity/merkle/verification.rs

## As built, 2027-01-01

Proving one leaf is in a tree: the path of sibling hashes from the leaf to the root, under RFC 6962 (checked as RFC 9162 describes). A path longer than the tree's height is refused before any hashing; a node offered as a leaf does not verify.

| Rule | Where it is tested |
| --- | --- |
| Every leaf of every size up to twenty proves and a node as a leaf does not | `every_leaf_of_every_size_up_to_twenty_proves_and_a_node_as_a_leaf_does_not` in this file |
