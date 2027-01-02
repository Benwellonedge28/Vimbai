<!-- Src Container Integrity interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `completeness.rs`, `manifest_integrity.rs`. The pinned owner design declares `src/container/integrity/mod.rs` at line 875.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Use approved library interfaces for package integrity and confidentiality; never design new primitives. Verify actual package bytes and scope before reference activation; transport metadata is not verified content. Expose only these mapped local interfaces: `chunk_integrity.rs`, `completeness.rs`, `container_integrity.rs`, `manifest_integrity.rs`, `segment_integrity.rs`. Importing the module changes no authority or durable state. Verify the declared composition of these previously qualified child contracts: `completeness.rs`, `manifest_integrity.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized versioned Book package and approved library interfaces
   ↓
Src Container Integrity interface composition
   ↓
verified package reader and selected importer
~~~

# Scalability

No semantic limit is imposed on eligible container / integrity module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ContainerUnsupported`, `ScopeMismatch`, `PackageUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `container_edition`, `book_id`, `manifest_revision`, `scope_ref`, `compatibility_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An archive metadata match with incomplete package bytes is refused without partial import or granting access. For this module, compare closure over `completeness.rs`, `manifest_integrity.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

## As built, 2027-01-02

Built in `mod.rs`.
