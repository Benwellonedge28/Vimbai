<!-- Concurrent Job Cost Updates; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned concurrent job cost updates verification for Costing `tests/concurrency`. Planned target `tests/concurrency/concurrent_job_cost_updates.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at source line 3793. The pinned owner design declares `tests/concurrency/concurrent_job_cost_updates.rs` at line 3793.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Write effects/idempotency outcome atomically when the adapter qualifies; a missing reply is OutcomeUnknown until queried by original ID. Offline changes stay provisional until accepted with current authority; replica acknowledgement is not a domain commit. Carry concurrent job cost updates as a typed input or output of the declared tests / concurrency contract; do not infer it from a shared label, zero or unrelated owner status.

# Integration

~~~text
scoped original operation and approved actor
   ↓
Concurrent Job Cost Updates
   ↓
durable costing and sync owner
~~~

# Scalability

No semantic limit is imposed on legitimate concurrent job cost updates inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`VersionConflict`, `OutcomeUnknown`, `AccessRevoked`, `BudgetExceeded`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `OperationId`, `BookId`, `ExpectedRevision`, `SourceRevision`, `CommitSequence`, `Outcome`, `Cursor`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Commit source capture, lose response, then retry original ID. The previous receipt returns once; changed payload under same ID conflicts. A revoked writer cannot finalize provisional offline work. For the concurrent job cost updates boundary, assert the named invariant without changing owner state; record missing coverage separately.
