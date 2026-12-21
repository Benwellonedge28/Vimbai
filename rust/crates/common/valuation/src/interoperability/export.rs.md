<!-- Export scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the export contract for Valuation `interoperability`. The pinned owner design declares `src/interoperability/export.rs` at line 1180.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Offline or replayed valuation is recalculated only under a new explicit basis; preserve exact decimal output and historical provenance, with no authority restored from cache. For export, enforce data-use scope and current authorization at the destination. An eligible source or locally cached record does not imply redistribution rights.

# Integration

~~~text
frozen historical request, edition history and original computation IDs
   ↓
Export scoped evidence
   ↓
read-only replay and review
~~~

# Scalability

No semantic limit is imposed on eligible export work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReplayBasisMismatch`, `EditionUnavailable`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `as_of`, `evidence_revision`, `operation_id`, `time_basis`, `cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Export estimate 12.345600 with source method edition and qualified cut. Preserve value's explicit precision and do not mark the exported estimate as owner recognition.
