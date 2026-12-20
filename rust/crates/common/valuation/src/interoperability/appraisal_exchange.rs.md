<!-- Appraisal exchange scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the appraisal exchange contract for Valuation `interoperability`. The pinned owner design declares `src/interoperability/appraisal_exchange.rs` at line 1175.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Offline or replayed valuation is recalculated only under a new explicit basis; preserve exact decimal output and historical provenance, with no authority restored from cache. For appraisal exchange, bind the interoperability record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

# Integration

~~~text
frozen historical request, edition history and original computation IDs
   ↓
Appraisal exchange scoped evidence
   ↓
read-only replay and review
~~~

# Scalability

No semantic limit is imposed on eligible appraisal exchange work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReplayBasisMismatch`, `EditionUnavailable`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `as_of`, `evidence_revision`, `operation_id`, `time_basis`, `cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Transfer an appraised amount USD110 and separately an unqualified USD110 candidate. Keep appraisal source, valuation date and evidence grade distinct after round-trip.
