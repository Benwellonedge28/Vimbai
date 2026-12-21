# Ownership

This file owns the commodity stock module surface contract for Inventory `commodity_stock`. The planned target `src/commodity_stock/mod.rs` appears in the [pinned master](../../INVENTORY-DESIGN.md) at source line 2328.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Use Common’s exact typed units. Packaging and historical conversion require qualified item, lot and edition; measured, estimated, missing and zero are distinct. Ingest records without executing physical operations or bypassing any storage or product control. Expose these mapped children: `agricultural_stock_reconciliation.rs`, `biological_asset_reference.rs`, `bulk_quantity.rs`, `commodity_batch_reference.rs`, `commodity_reconciliation.rs`, `commodity_reference.rs`, `grade_reference.rs`, `grading_binding.rs`, `harvest_reference.rs`, `harvested_produce_receipt.rs`, `measurement_adjustment_binding.rs`, `moisture_observation.rs`, `processing_reference.rs`, `purity_observation.rs`, `storage_condition_binding.rs`, `storage_loss.rs`. Module load is inert and cannot alter stock, offer or approval.

# Integration

```text
authorized measurements and qualified unit/packaging definitions
   ↓
commodity stock module surface
   ↓
exact measured stock candidates
```

Preserve original scoped source and exact evidence; catalogue definitions, accepted stock movement, independently verified valuation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible commodity stock module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownUnit`, `AmbiguousPackaging`, `MeasurementMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `ItemId`, `LotId`, `UnitId`, `DefinitionEdition`, `ExactMagnitude`, `ContextRef`, `MeasurementStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [B](../../INVENTORY-ACCEPTANCE-160.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L2328) declares this planned path. Nothing here asserts implemented behavior. Extend [B](../../INVENTORY-ACCEPTANCE-160.md#b) using only scoped synthetic fixtures:

Three R1 cartons at 12 units each make 36 historical units. R2 changing to 10 cannot rewrite the history. Variable package without a qualified lot measurement stays incomplete with no stock or posting effect.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
