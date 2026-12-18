# CURRENCY-SEPARATION

**Status:** Proposed / NotRun.

## Source declarations

- [ledger-core/double_entry--validate_money_lines](../batch-026-api/ledger-core/double_entry--validate_money_lines.md)
- [database/amounts--wire](../batch-026-api/database/amounts--wire.md)

## Required boundary

Bind each typed line to its admitted currency and never use a cross-currency scalar total to justify equality.

## Independent acceptance evidence

Compare equal nominal numbers labelled with different currencies; no exact single-currency financial entry qualifies without explicit authorized multi-currency semantics. Record the named build/profile, scope, before/after owner state and exact linking evidence; no expectation is a test result. Safe Rust only.
