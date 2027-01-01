# src/integrity/hash_chains/versioned_chain.rs

## As built, 2027-01-01

A Book's history may start under the old stamp and move to format 1. It moves once and never back: a legacy stamp after a format 1 entry breaks the history.

| Rule | Where it is tested |
| --- | --- |
| A history moves to format one once and never back | `a_history_moves_to_format_one_once_and_never_back` in this file |
