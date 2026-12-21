<!-- Error conformance; planned design only, no implementation claimed. -->

# Ownership

This file owns the error conformance contract for Gateway `conformance`. The pinned owner design declares `src/conformance/error_conformance.rs` at line 2674.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Equivalent typed errors retain original observed stage and certainty through adapter conversion. Report readiness from fresh accepted evidence only. Resource pressure may pause scoped work, not change financial results or authorization. No probing or live service tests in synthetic fixtures. Use synthetic authorized error conformance fixtures and verify outcomes, bounds and no unauthorized effects. No probes, exploit reproduction or live target operations.

# Integration

~~~text
registered service evidence and scoped policy budget
   ↓
Error conformance
   ↓
operators and defensive verification
~~~

# Scalability

No semantic limit is imposed on eligible error conformance work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReadinessUnknown`, `BudgetExceeded`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_id`, `health_kind`, `evidence_at`, `policy_edition`, `fixture_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archived integration scenario: NotRun. A missing health result leaves readiness unknown. A scoped fixture reaches its configured budget without blocking another tenant or silently truncating committed records. Isolated module check: Have one local query denied by unsupported version and another absent before execution. Both adapters must distinguish the two without promoting either to success.
