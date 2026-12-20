<!-- Src Profiles module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named profiles module interfaces, including `compatibility.rs`, `composition.rs`, `definition.rs`, `inheritance.rs`, `overrides.rs`, `precedence.rs`, `registry.rs`. The pinned owner design declares `src/profiles/mod.rs` at line 873.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Profile activation is a typed compatible selection, not a new Book grant. Preserve legacy profile history; unsupported/unknown IDs cannot infer Personal or Business silently. Expose the mapped local interfaces: `book/`, `compatibility.rs`, `composition.rs`, `definition.rs`, `deployment/`, `device/`, `industry/`, `inheritance.rs`, `organisation/`, `overrides.rs`, `precedence.rs`, `registry.rs`, `validation/`. Importing has no payment, authority, activation or execution side effects. Expose each previously verified child interface only in its declared role: `compatibility.rs`, `composition.rs`, `definition.rs`, `inheritance.rs`, `overrides.rs`, `precedence.rs`, `registry.rs`. Importing the group dispatches no work.

# Integration

~~~text
verified Book profile and versioned capability set
   ↓
Src Profiles module boundary
   ↓
Flutter presentation and qualified resolution
~~~

# Scalability

No semantic limit is imposed on eligible profiles module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileAmbiguous`, `ConfigurationConflict`, `MigrationUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_type_id`, `profile_revision`, `capability_id`, `legacy_mapping_ref`, `configuration_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Hustle and Sole Trader retain distinct IDs. A legacy Business with insufficient evidence remains mapped to unresolved legacy state, not a new default profile. In a synthetic composition fixture, import each previously qualified child (`compatibility.rs`, `composition.rs`, `definition.rs`, `inheritance.rs`, `overrides.rs`, `precedence.rs`, `registry.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
