<!-- Adapters/Gateway transport policy binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the transport policy binding contract for Gateway `configuration/policies`. The planned target `src/configuration/policies/transport_policy_binding.rs` appears in the pinned master at source line 553.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution; no external dispatch, authority change, or financial effect.

# Invariants

Report readiness from fresh accepted evidence only. Resource pressure may pause scoped work, not change financial results or authorization. No probing or live service tests in synthetic fixtures. For transport policy binding, resolve an approved registered route, contract version and authorized owner only. Do not expand destination scope or treat a transport response as independently applied.

# Integration

~~~text
registered service evidence and scoped policy budget
   ↓
Adapters/Gateway transport policy binding contract
   ↓
operators and defensive verification
~~~

# Scalability

No semantic limit is imposed on eligible transport policy binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReadinessUnknown`, `BudgetExceeded`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_id`, `health_kind`, `evidence_at`, `policy_edition`, `fixture_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A missing health result leaves readiness unknown. A scoped fixture reaches its configured budget without blocking another tenant or silently truncating committed records. Verify the transport policy binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
