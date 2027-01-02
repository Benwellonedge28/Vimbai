# src/canonicalisation/amount_encoding.rs

## As built, 2027-01-01

How an amount is written into canonical bytes: as an amount field holding its six-place text, every place shown. An amount with a digit past six places is refused before anything is written.

| Rule | Where it is tested |
| --- | --- |
| Twenty five and twenty five point oh write the same bytes and a seventh place writes none | `twenty_five_and_twenty_five_point_oh_write_the_same_bytes_and_a_seventh_place_writes_none` in this file |
