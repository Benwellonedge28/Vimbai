# src/canonicalisation/ordering.rs

## As built, 2027-01-01

The order things take in canonical bytes: fields by number, lines as recorded, dimensions by key. Nothing a platform's map or set happens to do decides an order.

| Rule | Where it is tested |
| --- | --- |
| Swapping two lines changes the commitment because order is part of the record | `swapping_two_lines_changes_the_commitment_because_order_is_part_of_the_record` in this file |
