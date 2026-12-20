<!-- Freshness / snapshot based freshness; planned design only, no implementation claimed. -->

# Ownership

This file owns the snapshot based freshness contract for Cache `freshness/evaluation`. The planned target `src/freshness/evaluation/snapshot_based_freshness.rs` appears in the [pinned master](../../../CACHE-DESIGN.md) at source line 1059.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected action is initiated by this companion.

# Invariants

Pending refresh does not make old values current. Publish cache refill only against the active generation and supplied clock; authorization and source revisions cannot be silently refreshed from cache. For snapshot based freshness, carry edition or generation, the effective and observed cutoffs and the applicable policy. A late or expired value cannot silently replace the eligible revision. Cache values are derived. Stale, inaccessible, missing and verified zero are different outcomes; only the authorized owner can qualify an authoritative result.

# Integration

~~~text
authoritative version transition and versioned freshness policy
   ↓
Freshness / snapshot based freshness
   ↓
generation-aware reader and refresher
~~~

# Scalability

No semantic limit is imposed on eligible snapshot based freshness work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `GenerationMismatch`, `ClockUnqualified`, `SourceStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `generation`, `invalidated_at`, `freshness`, `clock_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: For snapshot based freshness, carry edition or generation, the effective and observed cutoffs and the applicable policy. The latter must retain prior qualified state and cannot grant authority.
