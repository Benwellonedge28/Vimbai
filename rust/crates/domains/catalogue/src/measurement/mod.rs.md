<!-- Src Measurement interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `base_unit.rs`, `conversion_binding.rs`, `dimension_binding.rs`, `item_specific_conversion.rs`, `measurement_context.rs`, `measurement_validation.rs`, `packaging_unit.rs`, `purchasing_unit.rs`, `quantity_binding.rs`, `sales_unit.rs`, `service_unit.rs`. The pinned owner design declares `src/measurement/mod.rs` at line 822.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Attributes have explicit type, edition and parent scope. Bundle quantities and qualifiers require original owner references; no self-referential graph. Presentation, warranty description and effective terms cannot prove fulfillment or legal compliance. Expose these mapped children: `base_unit.rs`, `conversion_binding.rs`, `dimension_binding.rs`, `item_specific_conversion.rs`, `measurement_context.rs`, `measurement_validation.rs`, `packaging_unit.rs`, `purchasing_unit.rs`, `quantity_binding.rs`, `sales_unit.rs`, `service_unit.rs`. Module load is inert and cannot alter stock, offer or approval. Verify the declared composition of these previously qualified child contracts: `base_unit.rs`, `conversion_binding.rs`, `dimension_binding.rs`, `item_specific_conversion.rs`, `measurement_context.rs`, `measurement_validation.rs`, `packaging_unit.rs`, `purchasing_unit.rs`, `quantity_binding.rs`, `sales_unit.rs`, `service_unit.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified product definitions, compatible attributes and external unit references
   ↓
Src Measurement interface composition
   ↓
validated product, bundle or display views
~~~

# Scalability

No semantic limit is imposed on eligible measurement module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `VariantConflict`, `UnknownUnit`, `BundleCycle`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ParentId`, `VariantId`, `AttributeSchema`, `Locale`, `ComponentRef`, `UnitId`, `PackagingEdition`, `SourceEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A bundle of two pieces and an available replacement variant must resolve to exact stable component IDs. A cyclic A-to-B-to-A bundle is rejected before activation. For this module, compare closure over `base_unit.rs`, `conversion_binding.rs`, `dimension_binding.rs`, `item_specific_conversion.rs`, `measurement_context.rs`, `measurement_validation.rs`, `packaging_unit.rs`, `purchasing_unit.rs`, `quantity_binding.rs`, `sales_unit.rs`, `service_unit.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
