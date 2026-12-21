<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `asset_scope.rs`, `asset_state.rs`, `asset_types.rs`, `effective_time.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `measurement_basis.rs`, `ownership.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 221.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Class, physical custody, economic ownership and recording scope are distinct. Use stable IDs and sourced classification; a reference or possession alone does not establish title. Expose the mapped local interfaces: `asset_scope.rs`, `asset_state.rs`, `asset_types.rs`, `effective_time.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `measurement_basis.rs`, `ownership.rs`. Importing the module commits nothing and changes no authority. Keep the previously verified interfaces `asset_scope.rs`, `asset_state.rs`, `asset_types.rs`, `effective_time.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `measurement_basis.rs`, `ownership.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
authorized asset purchase or ownership evidence
   ↓
Src Foundation composition boundary
   ↓
asset register and measurement intake
~~~

# Scalability

No semantic limit is imposed on eligible foundation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OwnershipUnverified`, `ClassUnsupported`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_id`, `component_id`, `ownership_ref`, `class_edition`, `use_start`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A leased asset and an owned asset share serial display text. Keep separate ownership and use records; no acquisition or asset transfer is inferred. Exercise the composition with the verified neighboring interfaces `asset_scope.rs`, `asset_state.rs`, `asset_types.rs`, `effective_time.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `measurement_basis.rs`, `ownership.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
