# OFFLINE-ORIGINAL-BYTES

**Status:** Proposed / NotRun.

## Source declarations

- [database/offline_journal--command](../batch-026-api/database/offline_journal--command.md)
- [database/offline_confirmation--from_verified_submission](../batch-026-api/database/offline_confirmation--from_verified_submission.md)

## Required boundary

Preserve canonical submitted bytes, scope, lease and sequence. Keep provisional local operation distinct from confirmed owner application.

## Independent acceptance evidence

A provisional operation remains provisional until exact matching evidence; changing bytes holds original for resolution rather than relabeling the request. Record the named build/profile, scope, before/after owner state and exact linking evidence; no expectation is a test result. Safe Rust only.
