<!-- Historical Comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns the historical comparison contract for Valuation `historical`. The pinned owner design declares `src/historical/historical_comparison.rs` at line 1072.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Offline or replayed valuation is recalculated only under a new explicit basis; preserve exact decimal output and historical provenance, with no authority restored from cache. For historical comparison, preserve original record and event IDs, cutoff and last durable state. Resume within scope; late facts create newer revisions rather than rewriting frozen historical views.

# Integration

~~~text
frozen historical request, edition history and original computation IDs
   ↓
Historical Comparison
   ↓
read-only replay and review
~~~

# Scalability

No semantic limit is imposed on eligible historical comparison work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReplayBasisMismatch`, `EditionUnavailable`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `as_of`, `evidence_revision`, `operation_id`, `time_basis`, `cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A corrected observation arrives after the cutoff; reproducing the previous result uses the frozen old edition, while revaluation creates a new linked result. File-specific assertion: Offline or replayed valuation is recalculated only under a new explicit basis; preserve exact decimal output and historical provenance, with no authority restored from cache. Use synthetic typed records only; verify no owner mutation is inferred from this result.
