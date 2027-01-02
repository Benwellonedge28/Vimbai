# src/integrity/history/verification.rs

## As built, 2027-01-01

Verifying a Book's history from its start: continuous, each entry's bytes giving its commitment, and ending at a head that is then reported with how many entries lead to it.

| Rule | Where it is tested |
| --- | --- |
| A history with a changed entry does not verify | `a_history_with_a_changed_entry_does_not_verify` in this file |
