# src/integrity/merkle/node.rs

## As built, 2027-01-01

A node of a Merkle tree under RFC 6962: SHA-256 of the byte 0x01, then the left child's digest, then the right child's. The prefix means a node can never be passed off as a leaf, whose prefix is 0x00.

| Rule | Where it is tested |
| --- | --- |
| A node matches an independent computation and order matters | `a_node_matches_an_independent_computation_and_order_matters` in this file |
