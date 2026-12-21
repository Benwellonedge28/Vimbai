<!-- Src Classification module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named classification module interfaces, including `classification_assignment.rs`, `classification_mapping.rs`, `classification_provenance.rs`, `classification_reference.rs`, `classification_resolution.rs`, `classification_validation.rs`, `classification_version_binding.rs`. The pinned owner design declares `src/classification/mod.rs` at line 637.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Attributes have explicit type, edition and parent scope. Bundle quantities and qualifiers require original owner references; no self-referential graph. Presentation, warranty description and effective terms cannot prove fulfillment or legal compliance. Expose these mapped children: `classification_assignment.rs`, `classification_mapping.rs`, `classification_provenance.rs`, `classification_reference.rs`, `classification_resolution.rs`, `classification_validation.rs`, `classification_version_binding.rs`. Module load is inert and cannot alter stock, offer or approval. Expose each previously verified child interface only in its declared role: `classification_assignment.rs`, `classification_mapping.rs`, `classification_provenance.rs`, `classification_reference.rs`, `classification_resolution.rs`, `classification_validation.rs`, `classification_version_binding.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified product definitions, compatible attributes and external unit references
   ↓
Src Classification module boundary
   ↓
validated product, bundle or display views
~~~

# Scalability

No semantic limit is imposed on eligible classification module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `VariantConflict`, `UnknownUnit`, `BundleCycle`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ParentId`, `VariantId`, `AttributeSchema`, `Locale`, `ComponentRef`, `UnitId`, `PackagingEdition`, `SourceEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A bundle of two pieces and an available replacement variant must resolve to exact stable component IDs. A cyclic A-to-B-to-A bundle is rejected before activation. In a synthetic composition fixture, import each previously qualified child (`classification_assignment.rs`, `classification_mapping.rs`, `classification_provenance.rs`, `classification_reference.rs`, `classification_resolution.rs`, `classification_validation.rs`, `classification_version_binding.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
