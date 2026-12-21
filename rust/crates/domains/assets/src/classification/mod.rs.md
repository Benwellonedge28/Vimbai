<!-- Src Classification module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named classification module interfaces, including `asset_classes.rs`, `categories.rs`, `classification_rules.rs`, `custom_attributes.rs`, `reclassification.rs`, `taxonomy.rs`, `validation.rs`. The pinned owner design declares `src/classification/mod.rs` at line 233.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Class, physical custody, economic ownership and recording scope are distinct. Use stable IDs and sourced classification; a reference or possession alone does not establish title. Expose the mapped local interfaces: `asset_classes.rs`, `categories.rs`, `classification_rules.rs`, `custom_attributes.rs`, `reclassification.rs`, `taxonomy.rs`, `validation.rs`. Importing the module commits nothing and changes no authority. Expose each previously verified child interface only in its declared role: `asset_classes.rs`, `categories.rs`, `classification_rules.rs`, `custom_attributes.rs`, `reclassification.rs`, `taxonomy.rs`, `validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized asset purchase or ownership evidence
   ↓
Src Classification module boundary
   ↓
asset register and measurement intake
~~~

# Scalability

No semantic limit is imposed on eligible classification module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OwnershipUnverified`, `ClassUnsupported`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_id`, `component_id`, `ownership_ref`, `class_edition`, `use_start`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A leased asset and an owned asset share serial display text. Keep separate ownership and use records; no acquisition or asset transfer is inferred. In a synthetic composition fixture, import each previously qualified child (`asset_classes.rs`, `categories.rs`, `classification_rules.rs`, `custom_attributes.rs`, `reclassification.rs`, `taxonomy.rs`, `validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
