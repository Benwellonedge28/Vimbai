# src/integrity/proofs/inclusion.rs

## As built, 2027-01-01

An inclusion proof: that one entry's commitment is a leaf of a Merkle root of a stated size, by the path of siblings. The proof carries its format version, and a version not approved is refused before the path is read.

| Rule | Where it is tested |
| --- | --- |
| A proof in an unapproved format is refused though its path holds | `a_proof_in_an_unapproved_format_is_refused_though_its_path_holds` in this file |
