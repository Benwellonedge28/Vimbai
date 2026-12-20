<!-- Src Resources module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named resources module interfaces, including `allocation_execution_budget.rs`, `backpressure.rs`, `batch_policy.rs`, `calculation_execution_budget.rs`, `computation_budget.rs`, `costing_resource_profile.rs`, `execution_cancellation.rs`, `execution_checkpoint.rs`, `memory_budget.rs`, `optimisation_execution_budget.rs`, `resource_exhaustion.rs`, `storage_budget.rs`, `streaming_policy.rs`. The pinned owner design declares `src/resources/mod.rs` at line 3106.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Write effects/idempotency outcome atomically when the adapter qualifies; a missing reply is OutcomeUnknown until queried by original ID. Offline changes stay provisional until accepted with current authority; replica acknowledgement is not a domain commit. Declare only these mapped child interfaces: `allocation_execution_budget.rs`, `backpressure.rs`, `batch_policy.rs`, `calculation_execution_budget.rs`, `computation_budget.rs`, `costing_resource_profile.rs`, `execution_cancellation.rs`, `execution_checkpoint.rs`, `memory_budget.rs`, `optimisation_execution_budget.rs`, `resource_exhaustion.rs`, `storage_budget.rs`, `streaming_policy.rs`. Registration does not execute work. Expose each previously verified child interface only in its declared role: `allocation_execution_budget.rs`, `backpressure.rs`, `batch_policy.rs`, `calculation_execution_budget.rs`, `computation_budget.rs`, `costing_resource_profile.rs`, `execution_cancellation.rs`, `execution_checkpoint.rs`, `memory_budget.rs`, `optimisation_execution_budget.rs`, `resource_exhaustion.rs`, `storage_budget.rs`, `streaming_policy.rs`. Importing the group dispatches no work.

# Integration

~~~text
scoped original operation and approved actor
   ↓
Src Resources module boundary
   ↓
durable costing and sync owner
~~~

# Scalability

No semantic limit is imposed on legitimate resources module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`VersionConflict`, `OutcomeUnknown`, `AccessRevoked`, `BudgetExceeded`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `OperationId`, `BookId`, `ExpectedRevision`, `SourceRevision`, `CommitSequence`, `Outcome`, `Cursor`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Commit source capture, lose response, then retry original ID. The previous receipt returns once; changed payload under same ID conflicts. A revoked writer cannot finalize provisional offline work. In a synthetic composition fixture, import each previously qualified child (`allocation_execution_budget.rs`, `backpressure.rs`, `batch_policy.rs`, `calculation_execution_budget.rs`, `computation_budget.rs`, `costing_resource_profile.rs`, `execution_cancellation.rs`, `execution_checkpoint.rs`, `memory_budget.rs`, `optimisation_execution_budget.rs`, `resource_exhaustion.rs`, `storage_budget.rs`, `streaming_policy.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
