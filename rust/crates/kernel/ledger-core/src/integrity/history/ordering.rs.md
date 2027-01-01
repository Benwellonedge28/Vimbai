# src/integrity/history/ordering.rs

## As built, 2027-01-01

A history's order is its positions, not the times written on its entries. Entries recorded with earlier times at later positions are in order; positions out of order are not.

| Rule | Where it is tested |
| --- | --- |
| A later position with an earlier clock time is still in order | `a_later_position_with_an_earlier_clock_time_is_still_in_order` in this file |
