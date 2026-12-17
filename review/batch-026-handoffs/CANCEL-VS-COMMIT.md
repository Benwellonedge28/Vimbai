# CANCEL-VS-COMMIT

**Status:** Proposed / NotRun.

## Source declarations

- [ledger-services/state_machine--transition](../batch-026-api/ledger-services/state_machine--transition.md)
- [database/write--store_record](../batch-026-api/database/write--store_record.md)

## Required boundary

Cancellation is scoped intent, not a reversal of durable finance. Unknown owner result retains unresolved disposition.

## Independent acceptance evidence

Independent writer evidence must distinguish cancelled before apply from cancellation after accepted commit without changing the original receipt. Record the named build/profile, scope, before/after owner state and exact linking evidence; no expectation is a test result. Safe Rust only.
