<!-- Src Container Format module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named format module interfaces, including `compatibility.rs`, `encoding.rs`, `identifier.rs`, `profile.rs`, `version.rs`. The pinned owner design declares `src/container/format/mod.rs` at line 785.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Use approved library interfaces for package integrity and confidentiality; never design new primitives. Verify actual package bytes and scope before reference activation; transport metadata is not verified content. Expose only these mapped local interfaces: `compatibility.rs`, `encoding.rs`, `features.rs`, `identifier.rs`, `profile.rs`, `version.rs`. Importing the module changes no authority or durable state. Expose each previously verified child interface only in its declared role: `compatibility.rs`, `encoding.rs`, `identifier.rs`, `profile.rs`, `version.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized versioned Book package and approved library interfaces
   ↓
Src Container Format module boundary
   ↓
verified package reader and selected importer
~~~

# Scalability

No semantic limit is imposed on eligible container / format module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ContainerUnsupported`, `ScopeMismatch`, `PackageUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `container_edition`, `book_id`, `manifest_revision`, `scope_ref`, `compatibility_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An archive metadata match with incomplete package bytes is refused without partial import or granting access. In a synthetic composition fixture, import each previously qualified child (`compatibility.rs`, `encoding.rs`, `identifier.rs`, `profile.rs`, `version.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

## As built, 2027-01-02

Built in `mod.rs`.
