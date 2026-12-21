# Ownership

This file owns the planned snapshot consistency verification for Costing `tests/concurrency`. Planned target `tests/concurrency/snapshot_consistency.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at pinned source line 3796.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Write effects/idempotency outcome atomically when the adapter qualifies; a missing reply is OutcomeUnknown until queried by original ID. Offline changes stay provisional until accepted with current authority; replica acknowledgement is not a domain commit. Snapshot consistency binds the authoritative owner, stable source ID and exact revision. Keep unqualified, provisional and durable evidence distinct.

Pinned snapshot readers must not incorporate a concurrent new cost record on resume; a mismatch cannot be normalized by equal totals.

# Integration

```text
scoped original operation and approved actor
   ↓
snapshot consistency
   ↓
durable costing and sync owner
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate snapshot consistency inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`VersionConflict`, `OutcomeUnknown`, `AccessRevoked`, `BudgetExceeded`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `OperationId`, `BookId`, `ExpectedRevision`, `SourceRevision`, `CommitSequence`, `Outcome`, `Cursor`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): After reading page 1 ID S1, add new USD5 event. Read page 2 under S1 and verify unchanged rows/totals; reading under S2 may show the new record separately.

Original acceptance context: Use [S](../../COSTING-ACCEPTANCE-149.md#s) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
