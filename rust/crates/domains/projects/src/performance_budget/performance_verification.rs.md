<!-- Projects performance verification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `performance_budget/performance_verification.rs` boundary inside Projects. Its corresponding implementation path is `src/performance_budget/performance_verification.rs`.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Return explicit resumable partial work; never publish a truncated result as complete; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Capture workload, backend, topology, resource counters and quantiles; unmeasured claims are not release evidence. Return explicit resumable partial work; never publish a truncated result as complete.

# Integration

~~~text
authorized graph, projection data and deployment policy
   ↓
Projects performance verification contract
   ↓
Projects execution and recovery
~~~

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least BudgetExhausted / StaleContinuation. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `source_cut, continuation, work_budget_revision, accepted_count` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

**Proposed; NotRun.** Pause an authorized graph traversal after a budget of three work units. Resume against identical graph and scope, matching an uninterrupted reference result. Reject resume after graph revision or visibility changes. Verify the performance verification result tracks its own scoped evidence; an unavailable owner result stays unresolved.
