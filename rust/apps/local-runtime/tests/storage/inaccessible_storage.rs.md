<!-- Inaccessible Storage; planned design only, no implementation claimed. -->

# Ownership

This file owns the inaccessible storage verification fixture for Local Runtime `tests/storage`. The pinned owner design declares `tests/storage/inaccessible_storage.rs` at line 2958.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Report exact readiness and false/unknown separately; power and resource pressure use configured budgets, not silent deletion. No live targets or external calls in fixtures. Use synthetic inaccessible storage fixtures, verify exact expected outcome and no unintended writes. No physical equipment operations, live money effects or external test targets.

# Integration

~~~text
scoped operational observations and synthetic fixtures
   ↓
Inaccessible Storage
   ↓
runtime status and safe verification
~~~

# Scalability

No semantic limit is imposed on eligible inaccessible storage work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyUnknown`, `BudgetExceeded`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `dependency_ref`, `status_kind`, `budget_edition`, `observed_at`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. When shutdown begins during pending work, record what reached durable checkpoint and leave remainder resumable; readiness and graceful stop remain distinct. For the inaccessible storage boundary, assert the named invariant without changing owner state; record missing coverage separately.
