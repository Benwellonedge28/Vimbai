# Ownership

This file owns the statistics module surface contract for Notifications `statistics`. The planned target `src/statistics/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 2547.

Exact planned location: [pinned master](../../NOTIFICATIONS-DESIGN.md) line 2532; design only, not implementation or execution evidence.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Use bounded native concurrency with qualified worker fence and per-scope budgets. Deduplicate inputs by original source identity. Metrics report attempted, accepted and independently delivered separately; simulation is inert and does not enqueue actual delivery. Expose only declared child interfaces: `bounce_statistics.rs`, `category_distribution.rs`, `channel_distribution.rs`, `communication_relevance.rs`, `delivery_quality.rs`, `delivery_statistics.rs`, `digest_statistics.rs`, `duplicate_rate.rs`, `failure_statistics.rs`, `latency_statistics.rs`, `notification_counts.rs`, `notification_fatigue.rs`, `preference_effectiveness.rs`, `priority_distribution.rs`, `provider_reliability.rs`, `quality_report.rs`, `recipient_statistics.rs`, `retry_statistics.rs`, `statistics_freshness.rs`, `template_quality.rs`, `unread_counts.rs`. Import does not render, publish, transmit or grant access.

Reconciliation rule: Statistics facade distinguishes recorded receipt, delivery unknown and absence of observation. Exact direct child contracts: `category_distribution.rs`, `channel_distribution.rs`, `delivery_statistics.rs`, `digest_statistics.rs`, `failure_statistics.rs`, `latency_statistics.rs`, `notification_counts.rs`, `priority_distribution.rs`, `recipient_statistics.rs`, `retry_statistics.rs`, `statistics_freshness.rs`, `unread_counts.rs`.

# Integration

```text
qualified event owners and current fenced delivery workers
   ↓
statistics module surface
   ↓
bounded notice generation and independent operational views
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible statistics module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `BudgetExceeded`, `OutcomeUnknown`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `MessageId`, `Scope`, `Fence`, `OwnerSequence`, `StageReceipt`, `MetricsBasis`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Count synthetic notices N1 acknowledged, N2 unknown, N3 unobserved separately; do not count three delivered.

Apply [R](../../NOTIFICATIONS-ACCEPTANCE-156.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
