<!-- Inventory temporary stock location contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the temporary stock location contract for Inventory `locations/mobile`. The planned target `src/locations/mobile/temporary_stock_location.rs` appears in the pinned master at source line 582.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Product identity, stock item, lot/serial, warehouse, custody, legal ownership and amount are independently qualified. A printed barcode or equal label cannot create stock, grant permission or link Books. Preserve stable scoped IDs across revisions. Carry temporary stock location as an explicit typed record of the locations / mobile boundary, retaining its evidence status and original subject.

# Integration

~~~text
qualified Catalogue identity and scoped warehouse evidence
   ↓
Inventory temporary stock location contract
   ↓
Inventory item and location registry
~~~

# Scalability

No semantic limit is imposed on eligible temporary stock location work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IdentityAmbiguous`, `LocationUnqualified`, `OwnerMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BookId`, `StockItemId`, `CatalogueRef`, `LocationId`, `ContainerId`, `OwnerId`, `Revision`, `EffectiveInterval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Same barcode under two authorized catalogue editions and scopes must not merge two stock records. A warehouse rename preserves original location identity and past movements. Verify the temporary stock location result tracks its own scoped evidence; an unavailable owner result stays unresolved.
