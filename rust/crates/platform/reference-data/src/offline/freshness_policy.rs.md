<!-- Offline / freshness policy; planned design only, no implementation claimed. -->

# Ownership

This file owns the freshness policy contract for Reference Data `offline`. The planned target `src/offline/freshness_policy.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 1569.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage. No protected effect is executed here.

# Invariants

Verify actual bytes with established integrity interfaces, completeness, scope and edition before activation. Partial transfer or stale offline metadata cannot prove current reference data. For freshness policy, carry edition or generation, the effective and observed cutoffs and the applicable policy. A late or expired value cannot silently replace the eligible revision. A staged or aliased record is not an active owner edition; preserve scope, provenance and effective interval.

# Integration

~~~text
approved package metadata and qualified destination scope
   ↓
Offline / freshness policy
   ↓
staged replica activation
~~~

# Scalability

No semantic limit is imposed on eligible freshness policy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PackageIncomplete`, `ScopeMismatch`, `VersionStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `package_id`, `content_ref`, `scope_ref`, `checkpoint`, `edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/offline/freshness_policy.rs, use an isolated fixture for this contract: For freshness policy, carry edition or generation, the effective and observed cutoffs and the applicable policy. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
