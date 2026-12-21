<!-- Coherence / revision validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the revision validation contract for Cache `coherence/processing`. The planned target `src/coherence/processing/revision_validation.rs` appears in the [pinned master](../../../CACHE-DESIGN.md) at source line 1272.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected action is initiated here.

# Invariants

Pending refresh does not make old values current. Publish cache refill only against the active generation and supplied clock; authorization and source revisions cannot be silently refreshed from cache. For revision validation, carry edition or generation, the effective and observed cutoffs and the applicable policy. A late or expired value cannot silently replace the eligible revision. An authorized authoritative lookup is independent of a cache result. Stale, absent, unknown and verified zero are distinct states.

# Integration

~~~text
authoritative version transition and versioned freshness policy
   ↓
Coherence / revision validation
   ↓
generation-aware reader and refresher
~~~

# Scalability

No semantic limit is imposed on eligible revision validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `GenerationMismatch`, `ClockUnqualified`, `SourceStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `generation`, `invalidated_at`, `freshness`, `clock_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For revision validation, carry edition or generation, the effective and observed cutoffs and the applicable policy. Keep the count and labels equal but swap one owning identity or version; the candidate fails cutover and the original remains readable.
