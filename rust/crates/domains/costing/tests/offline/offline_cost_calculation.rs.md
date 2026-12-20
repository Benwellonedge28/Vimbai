<!-- Offline Cost Calculation; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned offline cost calculation verification for Costing `tests/offline`. Planned target `tests/offline/offline_cost_calculation.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at source line 3806. The pinned owner design declares `tests/offline/offline_cost_calculation.rs` at line 3806.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Write effects/idempotency outcome atomically when the adapter qualifies; a missing reply is OutcomeUnknown until queried by original ID. Offline changes stay provisional until accepted with current authority; replica acknowledgement is not a domain commit. Carry offline cost calculation as a typed input or output of the declared tests / offline contract; do not infer it from a shared label, zero or unrelated owner status.

# Integration

~~~text
scoped original operation and approved actor
   ↓
Offline Cost Calculation
   ↓
durable costing and sync owner
~~~

# Scalability

No semantic limit is imposed on legitimate offline cost calculation inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`VersionConflict`, `OutcomeUnknown`, `AccessRevoked`, `BudgetExceeded`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `OperationId`, `BookId`, `ExpectedRevision`, `SourceRevision`, `CommitSequence`, `Outcome`, `Cursor`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Commit source capture, lose response, then retry original ID. The previous receipt returns once; changed payload under same ID conflicts. A revoked writer cannot finalize provisional offline work. For the offline cost calculation boundary, assert the named invariant without changing owner state; record missing coverage separately.
