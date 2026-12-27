# items/inventory_item.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

One thing kept in stock, found by the code the business gives it.

| Rule | Where it is tested |
| --- | --- |
| A code is one item in its Book, and a request sent twice adds one | `a_code_is_one_item_in_its_book` |
| An item needs a code, a name and a unit that exists | `an_item_needs_a_code_a_name_and_a_unit` |
| What a package holds can change, and older movements keep what it held | `a_smaller_carton_does_not_change_what_was_recorded` in `movements/movement.rs` |

<!-- Inventory inventory item contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the inventory item contract for Inventory `items`. The planned target `src/items/inventory_item.rs` appears in the pinned master at source line 492.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Product identity, stock item, lot/serial, warehouse, custody, legal ownership and amount are independently qualified. A printed barcode or equal label cannot create stock, grant permission or link Books. Preserve stable scoped IDs across revisions. Carry inventory item as an explicit typed record of the items boundary, retaining its evidence status and original subject

# Integration

~~~text
qualified Catalogue identity and scoped warehouse evidence
   ↓
Inventory inventory item contract
   ↓
Inventory item and location registry
~~~

# Scalability

No semantic limit is imposed on eligible inventory item work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `IdentityAmbiguous`, `LocationUnqualified`, `OwnerMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `BookId`, `StockItemId`, `CatalogueRef`, `LocationId`, `ContainerId`, `OwnerId`, `Revision`, `EffectiveInterval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Same barcode under two authorized catalogue editions and scopes must not merge two stock records. A warehouse rename preserves original location identity and past movements. Check the inventory item boundary against the named owner proof.
