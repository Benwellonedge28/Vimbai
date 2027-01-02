# src/integrity/history/fork_detection.rs

## As built, 2027-01-01

Two copies of a Book's history fork where they hold different commitments at the same place. The first such place is reported; copies that agree wherever both have an entry have not forked, though one may be longer.

| Rule | Where it is tested |
| --- | --- |
| Two copies that differ at place two fork there | `two_copies_that_differ_at_place_two_fork_there` in this file |
