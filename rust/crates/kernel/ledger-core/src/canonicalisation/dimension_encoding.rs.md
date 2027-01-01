# src/canonicalisation/dimension_encoding.rs

## As built, 2027-01-01

How a line's dimensions are written: a list of key and value records in key order, so the order they were given in never changes the bytes.

| Rule | Where it is tested |
| --- | --- |
| The same dimensions given in any order write the same bytes | `the_same_dimensions_given_in_any_order_write_the_same_bytes` in this file |
