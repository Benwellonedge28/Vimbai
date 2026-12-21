<!-- Namespace generation scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the namespace generation contract for Cache `generations`. The pinned owner design declares `src/generations/namespace_generation.rs` at line 1155.

# Does not own

This file does not own provider actions, financial effects, delivery claims, or application mutations.

# Invariants

Pending refresh does not make old values current. Publish cache refill only against the active generation and supplied clock; authorization and source revisions cannot be silently refreshed from cache. For namespace generation, carry edition or generation, the effective and observed cutoffs and the applicable policy. A late or expired value cannot silently replace the eligible revision.

# Integration

~~~text
authoritative version transition and versioned freshness policy
   ↓
Namespace generation scoped evidence
   ↓
generation-aware reader and refresher
~~~

# Scalability

No semantic limit is imposed on eligible namespace generation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `GenerationMismatch`, `ClockUnqualified`, `SourceStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `generation`, `invalidated_at`, `freshness`, `clock_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A:G3 and B:G5 remain scoped despite equal captions; unavailable cannot reuse either generation.
