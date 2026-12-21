<!-- Missing releases scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the missing releases contract for Reference Data `synchronisation`. The pinned owner design declares `src/synchronisation/missing_releases.rs` at line 1615.

# Does not own

This file does not own provider actions, financial effects, delivery claims, or application mutations.

# Invariants

Verify actual bytes with established integrity interfaces, completeness, scope and edition before activation. Partial transfer or stale offline metadata cannot prove current reference data. For missing releases, link the synchronisation record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

# Integration

~~~text
approved package metadata and qualified destination scope
   ↓
Missing releases scoped evidence
   ↓
staged replica activation
~~~

# Scalability

No semantic limit is imposed on eligible missing releases work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PackageIncomplete`, `ScopeMismatch`, `VersionStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `package_id`, `content_ref`, `scope_ref`, `checkpoint`, `edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Local R1/R3 and advertised R1/R2/R3 yields a missing R2 gap without transfer or activation.
