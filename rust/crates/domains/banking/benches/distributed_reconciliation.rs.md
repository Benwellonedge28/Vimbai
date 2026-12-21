<!-- Distributed Reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the distributed reconciliation contract for Banking `benches`. The pinned owner design declares `benches/distributed_reconciliation.rs` at line 3284.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Measure actual accepted rows, memory and time; failed or incomplete runs cannot certify correctness or safe rollout. Only inert synthetic data. Measure distributed reconciliation in owned bounded fixtures with pinned source and output counts. Distinguish partial executions from qualified results.

# Integration

~~~text
owned reproducible fixture workloads
   ↓
Distributed Reconciliation
   ↓
performance qualification
~~~

# Scalability

No semantic limit is imposed on eligible distributed reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureInvalid`, `BudgetExceeded`, `IncompleteRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FixtureId`, `Snapshot`, `Scope`, `Rows`, `PeakMemory`, `Budget`, `RunStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Read 501 scoped fixture rows in pages with bounded resource use and exact matching coverage; cancellation reports partial rather than complete. For the distributed reconciliation boundary, assert the named invariant without changing owner state; record missing coverage separately.
