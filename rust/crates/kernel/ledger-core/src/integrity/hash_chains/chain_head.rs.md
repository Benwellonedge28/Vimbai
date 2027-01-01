# src/integrity/hash_chains/chain_head.rs

## As built, 2027-01-01

The head of a Book's chain: the last commitment and how many entries lead to it. A head is read from a verified walk, never taken on someone's word.

| Rule | Where it is tested |
| --- | --- |
| The head is the last commitment of a verified walk | `the_head_is_the_last_commitment_of_a_verified_walk` in this file |
