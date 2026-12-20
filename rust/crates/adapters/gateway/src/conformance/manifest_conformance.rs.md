<!-- Conformance / manifest conformance; planned design only, no implementation claimed. -->

# Ownership

This file owns the manifest conformance contract for Gateway `conformance`. The planned target `src/conformance/manifest_conformance.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 2669.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution. No protected effect is executed here.

# Invariants

Report readiness from fresh accepted evidence only. Resource pressure may pause scoped work, not change financial results or authorization. No probing or live service tests in synthetic fixtures. Use synthetic authorized manifest conformance fixtures and verify outcomes, bounds and no unauthorized effects. No probes, exploit reproduction or live target operations. The record describes supported shape or a qualified result only. It cannot forward a request, change access, or infer a downstream write.

# Integration

~~~text
registered service evidence and scoped policy budget
   ↓
Conformance / manifest conformance
   ↓
operators and defensive verification
~~~

# Scalability

No semantic limit is imposed on eligible manifest conformance work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReadinessUnknown`, `BudgetExceeded`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_id`, `health_kind`, `evidence_at`, `policy_edition`, `fixture_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/conformance/manifest_conformance.rs, use an isolated fixture for this contract: Use synthetic authorized manifest conformance fixtures and verify outcomes, bounds and no unauthorized effects. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
