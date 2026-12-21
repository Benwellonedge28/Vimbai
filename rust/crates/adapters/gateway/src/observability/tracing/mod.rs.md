<!-- Src Observability Tracing interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `admission_trace.rs`, `correlation_binding.rs`, `request_trace.rs`, `trace_redaction.rs`. The pinned owner design declares `src/observability/tracing/mod.rs` at line 2528.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Report readiness from fresh accepted evidence only. Resource pressure may pause scoped work, not change financial results or authorization. No probing or live service tests in synthetic fixtures. Expose only the mapped local interfaces: `admission_trace.rs`, `correlation_binding.rs`, `dispatch_trace.rs`, `request_trace.rs`, `trace_redaction.rs`. Importing creates no permission, network action or configuration mutation. Verify the declared composition of these previously qualified child contracts: `admission_trace.rs`, `correlation_binding.rs`, `request_trace.rs`, `trace_redaction.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
registered service evidence and scoped policy budget
   ↓
Src Observability Tracing interface composition
   ↓
operators and defensive verification
~~~

# Scalability

No semantic limit is imposed on eligible observability / tracing module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReadinessUnknown`, `BudgetExceeded`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_id`, `health_kind`, `evidence_at`, `policy_edition`, `fixture_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A missing health result leaves readiness unknown. A scoped fixture reaches its configured budget without blocking another tenant or silently truncating committed records. For this module, compare closure over `admission_trace.rs`, `correlation_binding.rs`, `request_trace.rs`, `trace_redaction.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
