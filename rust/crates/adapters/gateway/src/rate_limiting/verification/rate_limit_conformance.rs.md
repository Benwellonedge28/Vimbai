<!-- Gateway rate limit conformance; planned design only, no implementation claimed. -->

# Ownership

This file owns the rate limit conformance contract for Gateway `rate_limiting/verification`. The planned target `src/rate_limiting/verification/rate_limit_conformance.rs` appears in the pinned master at source line 1694.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Report readiness from fresh accepted evidence only. Resource pressure may pause scoped work, not change financial results or authorization. No probing or live service tests in synthetic fixtures. For rate limit conformance, use scoped operational budgets and controlled continuation. Pressure cannot grant access, drop durable work or change business semantics.

# Integration

~~~text
registered service evidence and scoped policy budget
   ↓
Gateway rate limit conformance
   ↓
operators and defensive verification
~~~

# Scalability

No semantic limit is imposed on eligible rate limit conformance work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReadinessUnknown`, `BudgetExceeded`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_id`, `health_kind`, `evidence_at`, `policy_edition`, `fixture_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A missing health result leaves readiness unknown. A scoped fixture reaches its configured budget without blocking another tenant or silently truncating committed records. Separately verify this rate limit conformance read model reports unavailable rather than making an unqualified owner result appear complete.
