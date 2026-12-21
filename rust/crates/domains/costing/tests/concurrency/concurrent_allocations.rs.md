# Ownership

This file owns the planned concurrent allocations verification for Costing `tests/concurrency`. Planned target `tests/concurrency/concurrent_allocations.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at pinned source line 3795.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Write effects/idempotency outcome atomically when the adapter qualifies; a missing reply is OutcomeUnknown until queried by original ID. Offline changes stay provisional until accepted with current authority; replica acknowledgement is not a domain commit. Carry concurrent allocations as a typed input or output of the declared tests / concurrency contract; do not infer it from a shared label, zero or unrelated owner status.

Concurrent claims of same eligible source component admit at most one ownership across procedures, with exact total conserved.

# Integration

```text
scoped original operation and approved actor
   ↓
concurrent allocations
   ↓
durable costing and sync owner
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate concurrent allocations inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`VersionConflict`, `OutcomeUnknown`, `AccessRevoked`, `BudgetExceeded`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `OperationId`, `BookId`, `ExpectedRevision`, `SourceRevision`, `CommitSequence`, `Outcome`, `Cursor`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Race independent allocation methods using one USD80 pool identity; observe one accepted allocation receipt and one conflict, with no second USD80 effect.

Original acceptance context: Use [S](../../COSTING-ACCEPTANCE-149.md#s) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
