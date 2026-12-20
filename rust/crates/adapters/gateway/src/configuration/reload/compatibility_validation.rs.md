<!-- Adapters/Gateway compatibility validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the compatibility validation contract for Gateway `configuration/reload`. The planned target `src/configuration/reload/compatibility_validation.rs` appears in the pinned master at source line 560.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution; no external dispatch, authority change, or financial effect.

# Invariants

Report readiness from fresh accepted evidence only. Resource pressure may pause scoped work, not change financial results or authorization. No probing or live service tests in synthetic fixtures. For compatibility validation, bind the configuration / reload interface to an approved scope and edition. Neither configuration nor availability alone establishes authority or an applied effect.

# Integration

~~~text
registered service evidence and scoped policy budget
   ↓
Adapters/Gateway compatibility validation contract
   ↓
operators and defensive verification
~~~

# Scalability

No semantic limit is imposed on eligible compatibility validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReadinessUnknown`, `BudgetExceeded`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_id`, `health_kind`, `evidence_at`, `policy_edition`, `fixture_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A missing health result leaves readiness unknown. A scoped fixture reaches its configured budget without blocking another tenant or silently truncating committed records. Verify the compatibility validation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
