# traversal/walk.rs

## As built, 2026-12-28

`ancestors` and `descendants` of a category in one edition, following broader links only, each category found once and nearest
first. Each step is charged to the caller's `WorkBudget`.

| Rule | Where it is tested |
| --- | --- |
| Ancestors and descendants are found once each, nearest first | `ancestors_and_descendants_are_found_once_each_nearest_first` in `registry/tests.rs` |
