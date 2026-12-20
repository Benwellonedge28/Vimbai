<!-- Costing allocation operation identity contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the allocation operation identity contract for Costing `idempotency`. Planned target `src/idempotency/allocation_operation_identity.rs` appears in the pinned master at source line 3003.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Write effects/idempotency outcome atomically when the adapter qualifies; a missing reply is OutcomeUnknown until queried by original ID. Offline changes stay provisional until accepted with current authority; replica acknowledgement is not a domain commit. For allocation operation identity, inspect the original operation and payload before resuming. Match the durable outcome and prevent repeated effects; changed payload under the same ID conflicts.

# Integration

~~~text
scoped original operation and approved actor
   ↓
Costing allocation operation identity contract
   ↓
durable costing and sync owner
~~~

# Scalability

No semantic limit is imposed on legitimate allocation operation identity inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`VersionConflict`, `OutcomeUnknown`, `AccessRevoked`, `BudgetExceeded`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `OperationId`, `BookId`, `ExpectedRevision`, `SourceRevision`, `CommitSequence`, `Outcome`, `Cursor`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** Commit source capture, lose response, then retry original ID. The previous receipt returns once; changed payload under same ID conflicts. A revoked writer cannot finalize provisional offline work. Separate synthetic fixture: Reuse the display label of allocation operation identity on a different exact identifier in a second owner namespace. The qualified first identifier stays distinct and the second cannot inherit its classification, relationship or authority.
