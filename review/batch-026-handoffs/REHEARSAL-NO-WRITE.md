# REHEARSAL-NO-WRITE

**Status:** Proposed / NotRun.

## Source declarations

- [ledger-services/double_entry--calculate_entry](../batch-026-api/ledger-services/double_entry--calculate_entry.md)
- [ledger-services/state_machine--create_document](../batch-026-api/ledger-services/state_machine--create_document.md)

## Required boundary

Return a proposal with confirmed no financial effects and exact typed classification; saving proposal metadata does not change that boundary.

## Independent acceptance evidence

Independent ledger cut and effect receipts remain unchanged after successful proposal, even when a Service document was stored. Record the named build/profile, scope, before/after owner state and exact linking evidence; no expectation is a test result. Safe Rust only.
