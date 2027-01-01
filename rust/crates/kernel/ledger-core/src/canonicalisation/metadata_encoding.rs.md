# src/canonicalisation/metadata_encoding.rs

## As built, 2027-01-01

Only facts on the committed list are written into an entry's bytes. A fact outside the list, such as a display colour, is refused rather than committed by accident, so its later change cannot break a stamp.

| Rule | Where it is tested |
| --- | --- |
| A display fact is never committed | `a_display_fact_is_never_committed` in this file |
