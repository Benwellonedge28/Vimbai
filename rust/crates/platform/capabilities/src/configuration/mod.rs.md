<!-- Src Configuration composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src configuration module surface and declared child composition, including `configuration.rs`, `defaults.rs`, `effective_configuration.rs`, `inheritance.rs`, `overrides.rs`, `precedence.rs`, `revision.rs`, `scope.rs`. The pinned owner design declares `src/configuration/mod.rs` at line 1270.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Profile activation is a typed compatible selection, not a new Book grant. Preserve legacy profile history; unsupported/unknown IDs cannot infer Personal or Business silently. Expose the mapped local interfaces: `configuration.rs`, `defaults.rs`, `effective_configuration.rs`, `feature_flags/`, `inheritance.rs`, `overrides.rs`, `precedence.rs`, `revision.rs`, `scope.rs`, `validation/`. Importing has no payment, authority, activation or execution side effects. Keep the previously verified interfaces `configuration.rs`, `defaults.rs`, `effective_configuration.rs`, `inheritance.rs`, `overrides.rs`, `precedence.rs`, `revision.rs`, `scope.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
verified Book profile and versioned capability set
   ↓
Src Configuration composition boundary
   ↓
Flutter presentation and qualified resolution
~~~

# Scalability

No semantic limit is imposed on eligible configuration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileAmbiguous`, `ConfigurationConflict`, `MigrationUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_type_id`, `profile_revision`, `capability_id`, `legacy_mapping_ref`, `configuration_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Hustle and Sole Trader retain distinct IDs. A legacy Business with insufficient evidence remains mapped to unresolved legacy state, not a new default profile. Exercise the composition with the verified neighboring interfaces `configuration.rs`, `defaults.rs`, `effective_configuration.rs`, `inheritance.rs`, `overrides.rs`, `precedence.rs`, `revision.rs`, `scope.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
