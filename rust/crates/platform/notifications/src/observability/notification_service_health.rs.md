<!-- Notification Service Health; planned design only, no implementation claimed. -->

# Ownership

This file owns the notification service health contract for Notifications `observability`. The pinned owner design declares `src/observability/notification_service_health.rs` at line 2633.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Use bounded native concurrency with qualified worker fence and per-scope budgets. Deduplicate inputs by original source identity. Metrics report attempted, accepted and independently delivered separately; simulation is inert and does not enqueue actual delivery. Carry notification service health with the exact qualified observability record. Do not infer another scope, source revision or owner outcome.

# Integration

~~~text
qualified event owners and current fenced delivery workers
   ↓
Notification Service Health
   ↓
bounded notice generation and independent operational views
~~~

# Scalability

No semantic limit is imposed on eligible notification service health work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `BudgetExceeded`, `OutcomeUnknown`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `MessageId`, `Scope`, `Fence`, `OwnerSequence`, `StageReceipt`, `MetricsBasis`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** One fixture event enters twice; one scoped intent is recorded. A cross-scope revoked worker cannot resume the attempt, and partial provider telemetry cannot upgrade an accepted-unconfirmed label. At this module boundary, assert: Use bounded native concurrency with qualified worker fence and per-scope budgets. Deduplicate inputs by original source identity. Metrics report attempted, accepted and independently delivered separately; simulation is inert and does not enqueue actual delivery. Carry notification service health with the exact qualified observability record. Do not infer another scope, source revision or owner outcome.
