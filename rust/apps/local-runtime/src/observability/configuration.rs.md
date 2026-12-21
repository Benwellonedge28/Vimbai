<!-- Configuration completeness evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the configuration contract for Local Runtime `observability`. The pinned owner design declares `src/observability/configuration.rs` at line 1611.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Report exact readiness and false/unknown separately; power and resource pressure use configured budgets, not silent deletion. No live targets or external calls in fixtures. For configuration, carry observability data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

# Integration

~~~text
scoped operational observations and synthetic fixtures
   ↓
Configuration completeness evidence
   ↓
runtime status and safe verification
~~~

# Scalability

No semantic limit is imposed on eligible configuration work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyUnknown`, `BudgetExceeded`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `dependency_ref`, `status_kind`, `budget_edition`, `observed_at`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. When shutdown begins during pending work, record what reached durable checkpoint and leave remainder resumable; readiness and graceful stop remain distinct. For this typed boundary: Compare a complete local synthetic observation with a second observation missing its required owner basis. Keep the original observed values for `dependency_ref`, `status_kind`, `budget_edition` distinct from the unqualified observation; do not flatten the difference to one success/default. Use a local synthetic fixture; observe no source writes.
