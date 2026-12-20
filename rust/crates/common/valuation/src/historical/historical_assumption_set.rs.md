<!-- Historical assumption set scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the historical assumption set contract for Valuation `historical`. The pinned owner design declares `src/historical/historical_assumption_set.rs` at line 1069.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Offline or replayed valuation is recalculated only under a new explicit basis; preserve exact decimal output and historical provenance, with no authority restored from cache. For historical assumption set, pin the explicit method edition, assumptions, cutoff and numeric context, and tag model output separately from verified observations. Reject unsupported model inputs.

# Integration

~~~text
frozen historical request, edition history and original computation IDs
   ↓
Historical assumption set scoped evidence
   ↓
read-only replay and review
~~~

# Scalability

No semantic limit is imposed on eligible historical assumption set work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReplayBasisMismatch`, `EditionUnavailable`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `as_of`, `evidence_revision`, `operation_id`, `time_basis`, `cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Estimate returns 100 under assumptions A1 with cut C1. Replay original inputs after A2 becomes current; retain 100 and A1 at C1 while newer edition stays independently qualified.
