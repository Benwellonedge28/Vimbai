# measurements/stock_quantity.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What somebody said, turned into the unit of the stock. Figures are kept as fractions and are rounded only when they are shown, to six decimal places, with `exact` set to false.

| Rule | Where it is tested |
| --- | --- |
| Any unit and any package becomes the unit of the stock | `any_unit_and_any_package_becomes_the_unit_of_the_stock` |
| Packages in packages, and no part of an item | `packages_in_packages_and_whole_items` |
| A liquid is sold by weight only with what a litre weighs, and who says so | `a_liquid_is_sold_by_weight_only_with_what_a_litre_weighs` |
| A package that varies is weighed each time | `a_package_that_varies_is_weighed_each_time` |
| A package that cannot hold the item is refused at once | `a_package_that_cannot_hold_the_item_is_refused_at_once` |
| Stock is told in the unit that is asked | `stock_is_told_in_the_unit_that_is_asked` |

<!-- Inventory stock quantity contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the stock quantity contract for Inventory `measurements`. The planned target `src/measurements/stock_quantity.rs` appears in the pinned master at source line 1062.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Use Common’s exact typed units. Packaging and historical conversion require qualified item, lot and edition; measured, estimated, missing and zero are distinct. Ingest records without executing physical operations or bypassing any storage or product control. Carry stock quantity as an explicit typed record of the measurements boundary, retaining its evidence status and original subject

# Integration

~~~text
authorized measurements and qualified unit/packaging definitions
   ↓
Inventory stock quantity contract
   ↓
exact measured stock candidates
~~~

# Scalability

No semantic limit is imposed on eligible stock quantity work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `UnknownUnit`, `AmbiguousPackaging`, `MeasurementMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `ObservationId`, `ItemId`, `LotId`, `UnitId`, `DefinitionEdition`, `ExactMagnitude`, `ContextRef`, `MeasurementStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Three R1 cartons hold 36 units under 12 per carton; after R2 changes to 10, historical quantity stays 36. Variable package without measured lot context stays unresolved. Check the stock quantity boundary against the named owner proof.
