<!-- Statistics / statistics freshness; planned design only, no implementation claimed. -->

# Ownership

This file owns the statistics freshness contract for Notifications `statistics`. The planned target `src/statistics/statistics_freshness.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 2544.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome. No protected effect is executed here.

# Invariants

Use bounded native concurrency with qualified worker fence and per-scope budgets. Deduplicate inputs by original source identity. Metrics report attempted, accepted and independently delivered separately; simulation is inert and does not enqueue actual delivery. Qualify authorized statistics freshness at a stable snapshot and evidence cutoff; cancelled/incomplete traversal cannot prove complete data. This record only describes qualified local inbox or preference history. It does not send, queue, route or resume any message.

# Integration

~~~text
qualified event owners and current fenced delivery workers
   ↓
Statistics / statistics freshness
   ↓
bounded notice generation and independent operational views
~~~

# Scalability

No semantic limit is imposed on eligible statistics freshness work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `BudgetExceeded`, `OutcomeUnknown`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `MessageId`, `Scope`, `Fence`, `OwnerSequence`, `StageReceipt`, `MetricsBasis`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/statistics/statistics_freshness.rs, use an isolated fixture for this contract: Qualify authorized statistics freshness at a stable snapshot and evidence cutoff; cancelled/incomplete traversal cannot prove complete data. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
