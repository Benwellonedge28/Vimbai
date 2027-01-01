# src/integrity/merkle/incremental.rs

## As built, 2027-01-01

Adding leaves to a tree kept as its right edge: one perfect subtree root for each set bit of the size. The root worked out from the edge equals a full build over every leaf, at every size.

| Rule | Where it is tested |
| --- | --- |
| Every size from one to sixty four matches a full build | `every_size_from_one_to_sixty_four_matches_a_full_build` in this file |
