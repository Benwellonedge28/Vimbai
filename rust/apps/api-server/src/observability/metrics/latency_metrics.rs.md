# Ownership

This file owns the latency metrics contract for Api Server `observability/metrics`. The planned target `src/observability/metrics/latency_metrics.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 4056.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Configuration visibility is not authority and health samples are not observed service readiness. Preserve per-item batch outcomes and separately record pending or unknown. For latency metrics, validate the applicable observability / metrics interface against its edition and scope. Separate requests, qualified outcomes and unknown response states.

Latency metrics distinguish missing measured duration from a measured zero and identify observation count.

# Integration

```text
authorized operational intent and independently observed evidence
   ↓
latency metrics
   ↓
scoped monitoring and administrative projections
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible latency metrics work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReadinessUnknown`, `PartialBatch`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `request_id`, `object_scope`, `status_kind`, `subject_ref`, `evidence_at`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fixture supplies 0 ms, 5 ms and one missing duration; report two observed values and one missing.

Apply [A06](../../../API-SERVER-ACCEPTANCE-175.md#a06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
