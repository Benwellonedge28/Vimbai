<!-- Local-Runtime health response binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the health response binding contract for Local Runtime `health`. The planned target `src/health/health_response_binding.rs` appears in the pinned master at source line 1638.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Report exact readiness and false/unknown separately; power and resource pressure use configured budgets, not silent deletion. No live targets or external calls in fixtures. For health response binding, bind deployment profile and independent observed status, with explicit unknown and unsupported outcomes. Registration without readiness or authority never grants a safe effect.

# Integration

~~~text
scoped operational observations and synthetic fixtures
   ↓
Local-Runtime health response binding
   ↓
runtime status and safe verification
~~~

# Scalability

No semantic limit is imposed on eligible health response binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyUnknown`, `BudgetExceeded`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `dependency_ref`, `status_kind`, `budget_edition`, `observed_at`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** When shutdown begins during pending work, record what reached durable checkpoint and leave remainder resumable; readiness and graceful stop remain distinct. Separately verify this health response binding read model reports unavailable rather than making an unqualified owner result appear complete.
