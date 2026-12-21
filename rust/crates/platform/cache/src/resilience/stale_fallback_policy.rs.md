<!-- Stale fallback policy scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the stale fallback policy contract for Cache `resilience`. The pinned owner design declares `src/resilience/stale_fallback_policy.rs` at line 2231.

# Does not own

This file does not own provider actions, financial effects, delivery claims, or application mutations.

# Invariants

Restored caches are disposable and may remain cold; never reapply them as source state. Do not merge identities by labels or renew freshness without owner evidence. For stale fallback policy, carry edition or generation, the effective and observed cutoffs and the applicable policy. A late or expired value cannot silently replace the eligible revision.

# Integration

~~~text
verified cache snapshot and original source references
   ↓
Stale fallback policy scoped evidence
   ↓
restart, migration and scoped read-through
~~~

# Scalability

No semantic limit is imposed on eligible stale fallback policy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SnapshotStale`, `CompatibilityMismatch`, `RestoreUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `checkpoint_revision`, `source_revision`, `original_operation_id`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Mock stale value survives only under explicit fixture policy with provenance; source unavailable yields no current result.
