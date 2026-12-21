<!-- Catalogue relationship validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the relationship validation contract for Catalogue `relationships`. The planned target `src/relationships/relationship_validation.rs` appears in the pinned master at source line 1284.

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants; no live communications, procurement execution or stock/financial effects.

# Invariants

Attributes have explicit type, edition and parent scope. Bundle quantities and qualifiers require original owner references; no self-referential graph. Presentation, warranty description and effective terms cannot prove fulfillment or legal compliance. Link qualified relationship validation to stable source, version, scope and typed status; presence of a reference does not itself establish completed operation

# Integration

~~~text
qualified product definitions, compatible attributes and external unit references
   ↓
Catalogue relationship validation contract
   ↓
validated product, bundle or display views
~~~

# Scalability

No semantic limit is imposed on eligible relationship validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `VariantConflict`, `UnknownUnit`, `BundleCycle`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `ParentId`, `VariantId`, `AttributeSchema`, `Locale`, `ComponentRef`, `UnitId`, `PackagingEdition`, `SourceEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: A bundle of two pieces and an available replacement variant must resolve to exact stable component IDs. A cyclic A-to-B-to-A bundle is rejected before activation. Check the relationship validation boundary against the named owner proof.
