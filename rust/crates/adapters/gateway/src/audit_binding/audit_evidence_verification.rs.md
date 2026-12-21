<!-- Audit binding / audit evidence verification; planned design only, no implementation claimed. -->

# Ownership

This file owns the audit evidence verification contract for Gateway `audit_binding`. The planned target `src/audit_binding/audit_evidence_verification.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 2562.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution. No protected effect is executed here.

# Invariants

Report readiness from fresh accepted evidence only. Resource pressure may pause scoped work, not change financial results or authorization. No probing or live service tests in synthetic fixtures. For audit evidence verification, carry exact source, verified attribution and observed status. Apply current disclosure rules and separate transport, application and completion. The record describes supported shape or a qualified result only. It cannot forward a request, change access, or infer a downstream write.

# Integration

~~~text
registered service evidence and scoped policy budget
   ↓
Audit binding / audit evidence verification
   ↓
operators and defensive verification
~~~

# Scalability

No semantic limit is imposed on eligible audit evidence verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReadinessUnknown`, `BudgetExceeded`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_id`, `health_kind`, `evidence_at`, `policy_edition`, `fixture_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/audit_binding/audit_evidence_verification.rs, use an isolated fixture for this contract: For audit evidence verification, carry exact source, verified attribution and observed status. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
