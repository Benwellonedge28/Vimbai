# Ownership

This file owns the capability management contract for Api Server `administration`. The planned target `src/administration/capability_management.rs` appears in the [pinned master](../../API-SERVER-DESIGN.md) at pinned source line 4114.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Configuration visibility is not authority and health samples are not observed service readiness. Preserve per-item batch outcomes and separately record pending or unknown. For capability management, validate the applicable administration interface against its edition and scope. Separate requests, qualified outcomes and unknown response states.

Represent capability configuration requests and versioned observed activation separately; metadata registration cannot certify readiness or downstream completion.

# Integration

```text
authorized operational intent and independently observed evidence
   ↓
capability management
   ↓
scoped monitoring and administrative projections
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible capability management work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReadinessUnknown`, `PartialBatch`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `request_id`, `object_scope`, `status_kind`, `subject_ref`, `evidence_at`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fixture admin change is accepted for applying a capability value but has no verified activation receipt. Show requested revision and pending activation, leaving current readiness unchanged.

Shared acceptance context: Apply [A06](../../API-SERVER-ACCEPTANCE-175.md#a06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
