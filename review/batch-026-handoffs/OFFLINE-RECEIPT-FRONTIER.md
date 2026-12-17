# OFFLINE-RECEIPT-FRONTIER

**Status:** Proposed / NotRun.

## Source declarations

- [database/offline_confirmation--receipt_id](../batch-026-api/database/offline_confirmation--receipt_id.md)
- [database/offline_confirmation--head_id](../batch-026-api/database/offline_confirmation--head_id.md)

## Required boundary

Bind receipt to original scoped device generation and ordered sequence and only move a confirmed frontier with closed prefix coverage.

## Independent acceptance evidence

A later valid receipt cannot close any earlier gap. Confirmed sequence and high observed sequence must be inspectable separately. Record the named build/profile, scope, before/after owner state and exact linking evidence; no expectation is a test result. Safe Rust only.
