# src/integrity/history/continuity.rs

## As built, 2027-01-01

A history is continuous when every entry is held once, in order, with none missing, each following the one before from the Book's start. Checking only the last entry is not checking the history.

| Rule | Where it is tested |
| --- | --- |
| A history from genesis is continuous and one starting later is not | `a_history_from_genesis_is_continuous_and_one_starting_later_is_not` in this file |
