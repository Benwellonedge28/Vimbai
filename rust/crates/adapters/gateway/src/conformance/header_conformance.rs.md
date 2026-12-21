# Ownership

This file owns the header conformance contract for Gateway `conformance`. The planned target `src/conformance/header_conformance.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 2673.

Exact planned placement: [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 2673; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Report readiness from fresh accepted evidence only. Resource pressure may pause scoped work, not change financial results or authorization. No probing or live service tests in synthetic fixtures. Use synthetic authorized header conformance fixtures and verify outcomes, bounds and no unauthorized effects. No probes, exploit reproduction or live target operations.

Reconciliation rule: A local conformance fixture checks the declared representation of ordinary metadata fields and keeps result status independent of transport outcomes.

# Integration

```text
registered service evidence and scoped policy budget
   ↓
header conformance
   ↓
operators and defensive verification
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible header conformance work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReadinessUnknown`, `BudgetExceeded`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_id`, `health_kind`, `evidence_at`, `policy_edition`, `fixture_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Inspect synthetic metadata fields schema edition 1 and record type Document; report conformance observation only, no action outcome.

Apply [G06](../../GATEWAY-ACCEPTANCE-174.md#g06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
