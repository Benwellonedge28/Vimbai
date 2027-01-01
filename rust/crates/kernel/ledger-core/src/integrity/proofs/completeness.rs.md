# src/integrity/proofs/completeness.rs

## As built, 2027-01-01

What a proof shows about completeness: a consistency proof shows the earlier tree is the start of the later one, and so nothing before its size was taken out. It shows nothing about entries after the later root.

| Rule | Where it is tested |
| --- | --- |
| A consistency proof covers up to the earlier size and no further | `a_consistency_proof_covers_up_to_the_earlier_size_and_no_further` in this file |
