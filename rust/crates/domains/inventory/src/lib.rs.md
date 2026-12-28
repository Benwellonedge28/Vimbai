# lib.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The root of the crate. Only the first part of Inventory exists: items, their units and packages, and movements. The rest of this design follows in phase P23.

# Ownership

This file owns the lib contract for Inventory `src`. The planned target `src/lib.rs` appears in the [pinned master](../INVENTORY-DESIGN.md) at source line 4336.

Exact owning design pin: [rust/crates/domains/inventory/INVENTORY-DESIGN.md:4336](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L4336).

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Product identity, stock item, lot/serial, warehouse, custody, legal ownership and amount are independently qualified. A printed barcode or equal label cannot create stock, grant permission or link Books. Preserve stable scoped IDs across revisions. Carry lib as an explicit typed record of the src boundary, retaining its evidence status and original subject.

**File-specific invariant:** Inventory root exposes distinct administrative item, lot, location, count, allocation evidence and compatibility descriptors without equating read records, independent acceptance receipts or stock custody. Module registration makes no stock, financial, external or physical effect. Direct owner-local child contracts: `adjustments/mod.rs.md`, `agricultural_stock/mod.rs.md`, `allocations/mod.rs.md`, `batches/mod.rs.md`, `commodity_stock/mod.rs.md`, `compatibility/mod.rs.md`, `composition/mod.rs.md`, `concurrency/mod.rs.md`, `configuration/mod.rs.md`, `consumption/mod.rs.md`, `containers/mod.rs.md`, `contracts/mod.rs.md`, `cost_layers/mod.rs.md`, `counting/mod.rs.md`, `custody/mod.rs.md`, `dispatch/mod.rs.md`, `disposition/mod.rs.md`, `distributed/mod.rs.md`, `document_binding/mod.rs.md`, `error.rs.md`, `events/mod.rs.md`, `expiry/mod.rs.md`, `federation/mod.rs.md`, `financial_integration/mod.rs.md`, `foundation/mod.rs.md`, `idempotency/mod.rs.md`, `identification/mod.rs.md`, `integration/mod.rs.md`, `intelligence/mod.rs.md`, `items/mod.rs.md`, `landed_cost/mod.rs.md`, `locations/mod.rs.md`, `losses/mod.rs.md`, `measurements/mod.rs.md`, `migration/mod.rs.md`, `movements/mod.rs.md`, `observations/mod.rs.md`, `offline/mod.rs.md`, `ownership/mod.rs.md`, `packing/mod.rs.md`, `performance/mod.rs.md`, `picking/mod.rs.md`, `planning/mod.rs.md`, `portability/mod.rs.md`, `privacy/mod.rs.md`, `production_stock/mod.rs.md`, `putaway/mod.rs.md`, `quality/mod.rs.md`, `queries/mod.rs.md`, `recalls/mod.rs.md`, `receiving/mod.rs.md`, `reconciliation/mod.rs.md`, `recovery/mod.rs.md`, `replenishment/mod.rs.md`, `reservations/mod.rs.md`, `returns/mod.rs.md`, `security/mod.rs.md`, `serials/mod.rs.md`, `stock/mod.rs.md`, `storage/mod.rs.md`, `storage_constraints/mod.rs.md`, `storage_operations/mod.rs.md`, `subsequent_measurement/mod.rs.md`, `traceability/mod.rs.md`, `transfers/mod.rs.md`, `valuation/mod.rs.md`, `warehouses/mod.rs.md`, `workloads/mod.rs.md`.

# Integration

```text
qualified Catalogue identity and scoped warehouse evidence
   ↓
lib
   ↓
Inventory item and location registry
```

Preserve original scoped source and exact evidence; catalogue definitions, accepted stock movement, independently verified valuation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible lib work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IdentityAmbiguous`, `LocationUnqualified`, `OwnerMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BookId`, `StockItemId`, `CatalogueRef`, `LocationId`, `ContainerId`, `OwnerId`, `Revision`, `EffectiveInterval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A](../INVENTORY-ACCEPTANCE-160.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two office-stationery lot records share a label but differ in Book and lot ID; one has count evidence and independently reported allocation, the other only a planned allocation. Reader preserves scoped records, reports missing receipt explicitly and infers no physical movement, custody change or posting.

Original acceptance trace: `rust/crates/domains/inventory/INVENTORY-ACCEPTANCE-160.md#a`. This is design qualification only; execution and owner acceptance remain NotRun.
