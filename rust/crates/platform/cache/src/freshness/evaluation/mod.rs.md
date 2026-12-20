<!-- Src Freshness Evaluation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src freshness evaluation module surface and declared child composition, including `bounded_staleness.rs`, `dependency_freshness.rs`, `freshness_resolution.rs`, `revision_based_freshness.rs`, `snapshot_based_freshness.rs`, `time_based_freshness.rs`. The pinned owner design declares `src/freshness/evaluation/mod.rs` at line 1056.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Pending refresh does not make old values current. Publish cache refill only against the active generation and supplied clock; authorization and source revisions cannot be silently refreshed from cache. Expose the mapped local interfaces: `bounded_staleness.rs`, `dependency_freshness.rs`, `freshness_resolution.rs`, `revision_based_freshness.rs`, `snapshot_based_freshness.rs`, `time_based_freshness.rs`. Importing the module performs no cache population, authoritative write or reference activation. Keep the previously verified interfaces `bounded_staleness.rs`, `dependency_freshness.rs`, `freshness_resolution.rs`, `revision_based_freshness.rs`, `snapshot_based_freshness.rs`, `time_based_freshness.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
authoritative version transition and versioned freshness policy
   ↓
Src Freshness Evaluation composition boundary
   ↓
generation-aware reader and refresher
~~~

# Scalability

No semantic limit is imposed on eligible freshness / evaluation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `GenerationMismatch`, `ClockUnqualified`, `SourceStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `generation`, `invalidated_at`, `freshness`, `clock_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Invalidate generation 7 during refill. A delayed generation-7 payload cannot repopulate generation 8 even if its TTL has not elapsed. Exercise the composition with the verified neighboring interfaces `bounded_staleness.rs`, `dependency_freshness.rs`, `freshness_resolution.rs`, `revision_based_freshness.rs`, `snapshot_based_freshness.rs`, `time_based_freshness.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
