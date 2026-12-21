<!-- Manifest Generation; planned design only, no implementation claimed. -->

# Ownership

This file owns the manifest generation contract for Reference Data `packages/export`. The pinned owner design declares `src/packages/export/manifest_generation.rs` at line 1461.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Verify actual bytes with established integrity interfaces, completeness, scope and edition before activation. Partial transfer or stale offline metadata cannot prove current reference data. For manifest generation, carry edition or generation, the effective and observed cutoffs and the applicable policy. A late or expired value cannot silently replace the eligible revision.

# Integration

~~~text
approved package metadata and qualified destination scope
   ↓
Manifest Generation
   ↓
staged replica activation
~~~

# Scalability

No semantic limit is imposed on eligible manifest generation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PackageIncomplete`, `ScopeMismatch`, `VersionStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `package_id`, `content_ref`, `scope_ref`, `checkpoint`, `edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Lose final chunk of a dataset package: verification and activation stop; previous qualified edition remains and the downloader resumes the missing range only. For the manifest generation boundary, assert the named invariant without changing owner state; record missing coverage separately.
