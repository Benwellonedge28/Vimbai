<!-- Coherence / immutable coherence; planned design only, no implementation claimed. -->

# Ownership

This file owns the immutable coherence contract for Cache `coherence/models`. The planned target `src/coherence/models/immutable_coherence.rs` appears in the [pinned master](../../../CACHE-DESIGN.md) at source line 1267.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected action is initiated by this companion.

# Invariants

Pending refresh does not make old values current. Publish cache refill only against the active generation and supplied clock; authorization and source revisions cannot be silently refreshed from cache. For immutable coherence, link the coherence / models record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition. Cache values are derived. Stale, inaccessible, missing and verified zero are different outcomes; only the authorized owner can qualify an authoritative result.

# Integration

~~~text
authoritative version transition and versioned freshness policy
   ↓
Coherence / immutable coherence
   ↓
generation-aware reader and refresher
~~~

# Scalability

No semantic limit is imposed on eligible immutable coherence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `GenerationMismatch`, `ClockUnqualified`, `SourceStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `generation`, `invalidated_at`, `freshness`, `clock_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: For immutable coherence, link the coherence / models record to its original source edition, scope and cutoff. The latter must retain prior qualified state and cannot grant authority.
