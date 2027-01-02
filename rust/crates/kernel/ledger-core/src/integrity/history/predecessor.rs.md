# src/integrity/history/predecessor.rs

## As built, 2027-01-01

Each committed entry names the one before it: its predecessor is exactly the commitment of the entry one place earlier, and its place is one more. A history where this fails anywhere is broken at that place.

| Rule | Where it is tested |
| --- | --- |
| A history with an entry left out breaks at the gap | `a_history_with_an_entry_left_out_breaks_at_the_gap` in this file |
