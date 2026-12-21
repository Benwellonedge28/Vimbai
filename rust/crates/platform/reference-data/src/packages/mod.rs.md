<!-- Src Packages interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compatibility.rs`, `contents.rs`, `dependencies.rs`, `integrity_manifest.rs`, `licence_manifest.rs`, `package_id.rs`, `package_manifest.rs`, `provenance.rs`. The pinned owner design declares `src/packages/mod.rs` at line 1442.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Verify actual bytes with established integrity interfaces, completeness, scope and edition before activation. Partial transfer or stale offline metadata cannot prove current reference data. Expose the mapped local interfaces: `compatibility.rs`, `contents.rs`, `dependencies.rs`, `export/`, `installation/`, `integrity_manifest.rs`, `licence_manifest.rs`, `package_id.rs`, `package_manifest.rs`, `provenance.rs`, `removal/`. Importing the module performs no cache population, authoritative write or reference activation. Verify the declared composition of these previously qualified child contracts: `compatibility.rs`, `contents.rs`, `dependencies.rs`, `integrity_manifest.rs`, `licence_manifest.rs`, `package_id.rs`, `package_manifest.rs`, `provenance.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved package metadata and qualified destination scope
   ↓
Src Packages interface composition
   ↓
staged replica activation
~~~

# Scalability

No semantic limit is imposed on eligible packages module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PackageIncomplete`, `ScopeMismatch`, `VersionStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `package_id`, `content_ref`, `scope_ref`, `checkpoint`, `edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Lose final chunk of a dataset package: verification and activation stop; previous qualified edition remains and the downloader resumes the missing range only. For this module, compare closure over `compatibility.rs`, `contents.rs`, `dependencies.rs`, `integrity_manifest.rs`, `licence_manifest.rs`, `package_id.rs`, `package_manifest.rs`, `provenance.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
