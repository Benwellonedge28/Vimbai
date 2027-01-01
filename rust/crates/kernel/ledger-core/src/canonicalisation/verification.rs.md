# src/canonicalisation/verification.rs

## As built, 2027-01-01

Checking stored bytes: encode the entry again at its place and compare with the commitment held. Bytes that come out different mean the entry, its place or its predecessor changed.

| Rule | Where it is tested |
| --- | --- |
| An entry changed after its stamp does not verify | `an_entry_changed_after_its_stamp_does_not_verify` in this file |
