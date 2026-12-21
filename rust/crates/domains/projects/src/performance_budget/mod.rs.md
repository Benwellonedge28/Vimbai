# Ownership

This file owns the proposed `performance_budget/mod.rs` boundary inside Projects. Its corresponding implementation path is `src/performance_budget/mod.rs`.


Exact planned placement: [pinned master](../../PROJECTS-DESIGN.md) at source line 3255; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Return explicit resumable partial work; never publish a truncated result as complete.

# Invariants

Expose operational budgets and measurement conventions without hardcoded semantic project caps. Return explicit resumable partial work; never publish a truncated result as complete.

Reconciliation rule: Report budget-limited measurement pages with exact processed ranges and stable continuation, not a full aggregate over unseen work. Explicit child contracts: `batch_processing.rs`, `bounded_graph_traversal.rs`, `cache_contract.rs`, `incremental_progress_rollup.rs`, `incremental_scheduling.rs`, `large_portfolio_processing.rs`, `large_programme_processing.rs`, `large_project_processing.rs`, `performance_verification.rs`, `projection_reconstruction.rs`, `resource_budget.rs`, `resource_profile.rs`, `streaming_queries.rs`.

# Integration

```text
authorized graph, projection data and deployment policy
   ↓
performance_budget/mod.rs
   ↓
Projects execution and recovery
```

Verify the owning scoped ID and edition before evaluating this boundary; preserve existing callers and wire contracts.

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

File-specific acceptance (NotRun): Given five synthetic measurement rows and a processing budget of three, return first three rows and explicit incomplete cursor; full total is absent.

See [R07](../../PROJECTS-FOUNDATIONS-AND-CUTOVER-ACCEPTANCE-116.md#r07). Status: **NotRun**. Assert the invariant above on a qualified fixture and its nearest rejected counterpart, with no work applied outside this boundary.
