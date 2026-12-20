<!-- Notifications realtime delivery binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the realtime delivery binding contract for Notifications `event_binding`. The planned target `src/event_binding/realtime_delivery_binding.rs` appears in the pinned master at source line 1831.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Use bounded native concurrency with qualified worker fence and per-scope budgets. Deduplicate inputs by original source identity. Metrics report attempted, accepted and independently delivered separately; simulation is inert and does not enqueue actual delivery. Keep realtime delivery binding pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt.

# Integration

~~~text
qualified event owners and current fenced delivery workers
   ↓
Notifications realtime delivery binding
   ↓
bounded notice generation and independent operational views
~~~

# Scalability

No semantic limit is imposed on eligible realtime delivery binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `BudgetExceeded`, `OutcomeUnknown`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `MessageId`, `Scope`, `Fence`, `OwnerSequence`, `StageReceipt`, `MetricsBasis`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** One fixture event enters twice; one scoped intent is recorded. A cross-scope revoked worker cannot resume the attempt, and partial provider telemetry cannot upgrade an accepted-unconfirmed label. Separately verify this realtime delivery binding read model reports unavailable rather than making an unqualified owner result appear complete.
