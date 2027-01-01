# src/integrity/hash_chains/legacy.rs

## As built, 2027-01-01

Entries stamped before format 1 keep their old stamp: SHA-256 of the previous stamp's text followed by the entry's compact JSON with sorted keys. This is kept exactly so old histories still verify; nothing new is stamped this way.

| Rule | Where it is tested |
| --- | --- |
| The old stamp ignores key order and depends on the one before | `the_old_stamp_ignores_key_order_and_depends_on_the_one_before` in this file |
