<!-- Inventory agricultural stock reconciliation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the agricultural stock reconciliation contract for Inventory `agricultural_stock`. The planned target `src/agricultural_stock/agricultural_stock_reconciliation.rs` appears in the pinned master at source line 2347.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Use Common’s exact typed units. Packaging and historical conversion require qualified item, lot and edition; measured, estimated, missing and zero are distinct. Ingest records without executing physical operations or bypassing any storage or product control. For agricultural stock reconciliation, reconcile exact original references and amounts by cutoff; mismatched linkage or unexplained residual remains independently visible.

# Integration

~~~text
authorized measurements and qualified unit/packaging definitions
   ↓
Inventory agricultural stock reconciliation contract
   ↓
exact measured stock candidates
~~~

# Scalability

No semantic limit is imposed on eligible agricultural stock reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownUnit`, `AmbiguousPackaging`, `MeasurementMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `ItemId`, `LotId`, `UnitId`, `DefinitionEdition`, `ExactMagnitude`, `ContextRef`, `MeasurementStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Three R1 cartons hold 36 units under 12 per carton; after R2 changes to 10, historical quantity stays 36. Variable package without measured lot context stays unresolved. Verify the agricultural stock reconciliation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
