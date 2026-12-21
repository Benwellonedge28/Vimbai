<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `effective_period.rs`, `identifiers.rs`, `invariants.rs`, `inventory_scope.rs`, `measurement_binding.rs`, `monetary_binding.rs`, `operational_context.rs`, `provenance.rs`, `quantity_binding.rs`, `revision.rs`, `temporal_context.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 447.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Product identity, stock item, lot/serial, warehouse, custody, legal ownership and amount are independently qualified. A printed barcode or equal label cannot create stock, grant permission or link Books. Preserve stable scoped IDs across revisions. Expose these mapped children: `effective_period.rs`, `identifiers.rs`, `invariants.rs`, `inventory_scope.rs`, `measurement_binding.rs`, `monetary_binding.rs`, `operational_context.rs`, `provenance.rs`, `quantity_binding.rs`, `revision.rs`, `temporal_context.rs`. Module load is inert and cannot alter stock, offer or approval. Keep the previously verified interfaces `effective_period.rs`, `identifiers.rs`, `invariants.rs`, `inventory_scope.rs`, `measurement_binding.rs`, `monetary_binding.rs`, `operational_context.rs`, `provenance.rs`, `quantity_binding.rs`, `revision.rs`, `temporal_context.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified Catalogue identity and scoped warehouse evidence
   ↓
Src Foundation composition boundary
   ↓
Inventory item and location registry
~~~

# Scalability

No semantic limit is imposed on eligible foundation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IdentityAmbiguous`, `LocationUnqualified`, `OwnerMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BookId`, `StockItemId`, `CatalogueRef`, `LocationId`, `ContainerId`, `OwnerId`, `Revision`, `EffectiveInterval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Same barcode under two authorized catalogue editions and scopes must not merge two stock records. A warehouse rename preserves original location identity and past movements. Exercise the composition with the verified neighboring interfaces `effective_period.rs`, `identifiers.rs`, `invariants.rs`, `inventory_scope.rs`, `measurement_binding.rs`, `monetary_binding.rs`, `operational_context.rs`, `provenance.rs`, `quantity_binding.rs`, `revision.rs`, `temporal_context.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
