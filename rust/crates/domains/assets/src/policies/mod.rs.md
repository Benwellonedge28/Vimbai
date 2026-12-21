<!-- Src Policies interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `asset_class_policy.rs`, `capitalization_policy.rs`, `depreciation_policy.rs`, `jurisdiction_profile.rs`, `measurement_policy.rs`, `policy_reference.rs`, `policy_resolution.rs`, `policy_transition.rs`, `policy_version.rs`. The pinned owner design declares `src/policies/mod.rs` at line 660.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Class, physical custody, economic ownership and recording scope are distinct. Use stable IDs and sourced classification; a reference or possession alone does not establish title. Expose the mapped local interfaces: `asset_class_policy.rs`, `capitalization_policy.rs`, `depreciation_policy.rs`, `jurisdiction_profile.rs`, `measurement_policy.rs`, `policy_reference.rs`, `policy_resolution.rs`, `policy_transition.rs`, `policy_version.rs`. Importing the module commits nothing and changes no authority. Verify the declared composition of these previously qualified child contracts: `asset_class_policy.rs`, `capitalization_policy.rs`, `depreciation_policy.rs`, `jurisdiction_profile.rs`, `measurement_policy.rs`, `policy_reference.rs`, `policy_resolution.rs`, `policy_transition.rs`, `policy_version.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized asset purchase or ownership evidence
   ↓
Src Policies interface composition
   ↓
asset register and measurement intake
~~~

# Scalability

No semantic limit is imposed on eligible policies module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OwnershipUnverified`, `ClassUnsupported`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_id`, `component_id`, `ownership_ref`, `class_edition`, `use_start`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A leased asset and an owned asset share serial display text. Keep separate ownership and use records; no acquisition or asset transfer is inferred. For this module, compare closure over `asset_class_policy.rs`, `capitalization_policy.rs`, `depreciation_policy.rs`, `jurisdiction_profile.rs`, `measurement_policy.rs`, `policy_reference.rs`, `policy_resolution.rs`, `policy_transition.rs`, `policy_version.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
