<!-- Concurrency module composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the concurrency module surface contract for Costing `concurrency`. Planned target `src/concurrency/mod.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at source line 2976. The pinned owner design declares `src/concurrency/mod.rs` at line 2976.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Write effects/idempotency outcome atomically when the adapter qualifies; a missing reply is OutcomeUnknown until queried by original ID. Offline changes stay provisional until accepted with current authority; replica acknowledgement is not a domain commit. Declare only these mapped child interfaces: `atomic_cost_accumulation.rs`, `concurrency_conflict.rs`, `concurrent_allocation.rs`, `concurrent_cost_capture.rs`, `concurrent_job_cost_update.rs`, `concurrent_standard_update.rs`, `cost_pool_revision.rs`, `cost_rate_revision.rs`, `cost_record_revision.rs`, `expected_revision.rs`, `snapshot_consistency.rs`. Registration does not execute work. Verify these unchanged named child design contracts: `atomic_cost_accumulation.rs`, `concurrency_conflict.rs`, `concurrent_allocation.rs`, `concurrent_cost_capture.rs`, `concurrent_job_cost_update.rs`, `concurrent_standard_update.rs`, `cost_pool_revision.rs`, `cost_rate_revision.rs`, `cost_record_revision.rs`, `expected_revision.rs`, `snapshot_consistency.rs`. This composition does not create a new owner or promote a partial result.

# Integration

~~~text
scoped original operation and approved actor
   ↓
Concurrency module composition
   ↓
durable costing and sync owner
~~~

# Scalability

No semantic limit is imposed on legitimate concurrency module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`VersionConflict`, `OutcomeUnknown`, `AccessRevoked`, `BudgetExceeded`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `OperationId`, `BookId`, `ExpectedRevision`, `SourceRevision`, `CommitSequence`, `Outcome`, `Cursor`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Commit source capture, lose response, then retry original ID. The previous receipt returns once; changed payload under same ID conflicts. A revoked writer cannot finalize provisional offline work. Exercise `atomic_cost_accumulation.rs`, `concurrency_conflict.rs`, `concurrent_allocation.rs`, `concurrent_cost_capture.rs`, `concurrent_job_cost_update.rs`, `concurrent_standard_update.rs`, `cost_pool_revision.rs`, `cost_rate_revision.rs`, `cost_record_revision.rs`, `expected_revision.rs`, `snapshot_consistency.rs` with an isolated module reader: require the same scoped results as the child fixtures and leave unavailable prerequisites incomplete. Import alone causes no source write.
