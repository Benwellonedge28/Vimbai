# src/canonicalisation/identifier_encoding.rs

## As built, 2027-01-01

How an identifier is written: its kind byte, then its text. Two identifiers of different kinds with the same text never give the same bytes, and an empty identifier is refused.

| Rule | Where it is tested |
| --- | --- |
| An entry and an account both called one write different bytes | `an_entry_and_an_account_both_called_one_write_different_bytes` in this file |
