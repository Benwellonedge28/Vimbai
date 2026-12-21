# Ownership

This file owns the simulation module surface contract for Notifications `simulation`. The planned target `src/simulation/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at pinned source line 2766.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Use bounded native concurrency with qualified worker fence and per-scope budgets. Deduplicate inputs by original source identity. Metrics report attempted, accepted and independently delivered separately; simulation is inert and does not enqueue actual delivery. Expose only declared child interfaces: `delivery_plan_simulation.rs`, `fanout_estimation.rs`, `preference_simulation.rs`, `side_effect_guard.rs`, `simulated_clock_binding.rs`, `simulated_delivery.rs`, `simulated_provider.rs`, `simulated_recipient.rs`, `simulation_context.rs`, `simulation_report.rs`, `template_preview.rs`. Import does not render, publish, transmit or grant access.

Bind simulated result to simulated clock, audience cut and policy edition; keep existing real receipts distinct.

# Integration

```text
qualified event owners and current fenced delivery workers
   ↓
simulation module surface
   ↓
bounded notice generation and independent operational views
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible simulation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `BudgetExceeded`, `OutcomeUnknown`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `MessageId`, `Scope`, `Fence`, `OwnerSequence`, `StageReceipt`, `MetricsBasis`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Same intent R1 has one actual accepted-unconfirmed read and simulated delivered case. Actual panel stays unconfirmed; hypothetical panel clearly labeled.

Original acceptance context: Apply [R](../../NOTIFICATIONS-ACCEPTANCE-156.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
