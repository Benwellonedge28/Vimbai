<!-- Valuation historical input snapshot contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the historical input snapshot contract for Valuation `historical`. The planned target `src/historical/historical_input_snapshot.rs` appears in the pinned master at source line 1068.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Offline or replayed valuation is recalculated only under a new explicit basis; preserve exact decimal output and historical provenance, with no authority restored from cache. For historical input snapshot, preserve original record and event IDs, cutoff and last durable state. Resume within scope; late facts create newer revisions rather than rewriting frozen historical views.

# Integration

~~~text
frozen historical request, edition history and original computation IDs
   ↓
Valuation historical input snapshot contract
   ↓
read-only replay and review
~~~

# Scalability

No semantic limit is imposed on eligible historical input snapshot work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReplayBasisMismatch`, `EditionUnavailable`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `as_of`, `evidence_revision`, `operation_id`, `time_basis`, `cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A corrected observation arrives after the cutoff; reproducing the previous result uses the frozen old edition, while revaluation creates a new linked result. Verify the historical input snapshot result tracks its own scoped evidence; an unavailable owner result stays unresolved.
