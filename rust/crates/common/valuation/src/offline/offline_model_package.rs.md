<!-- Offline Model Package typed evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the offline model package contract for Valuation `offline`. The pinned owner design declares `src/offline/offline_model_package.rs` at line 1126.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Offline or replayed valuation is recalculated only under a new explicit basis; preserve exact decimal output and historical provenance, with no authority restored from cache. For offline model package, pin the explicit method edition, assumptions, cutoff and numeric context, and tag model output separately from verified observations. Reject unsupported model inputs.

# Integration

~~~text
frozen historical request, edition history and original computation IDs
   ↓
Offline Model Package typed evidence
   ↓
read-only replay and review
~~~

# Scalability

No semantic limit is imposed on eligible offline model package work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReplayBasisMismatch`, `EditionUnavailable`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `as_of`, `evidence_revision`, `operation_id`, `time_basis`, `cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A corrected observation arrives after the cutoff; reproducing the previous result uses the frozen old edition, while revaluation creates a new linked result. For this typed boundary: Page an original synthetic cut under `evidence_revision` A; after staging B and one new row, `cursor` for A never includes the B-only row. Use a local synthetic fixture; observe no source writes.
