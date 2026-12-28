# Catalogue: `src/commercial/catalogue`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

Choosing what is sold or bought, and keeping the price as it was. The owner is `domains/catalogue`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `offering_reference.rs` | A product or service and its revision. |
| `product_selection.rs` | A product with its options and unit. |
| `service_selection.rs` | A service with its scope and duration. |
| `price_snapshot_binding.rs` | Price, currency, tax basis and the date it was read. |
| `quotation_binding.rs` | Offers a quotation includes. |
| `availability_binding.rs` | Whether it can be offered. Stock comes from Inventory. |
| `catalogue_operation_binding.rs` | Add, change or withdraw an offering through its owner. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- A document keeps the price it was made with. Changing the catalogue never changes an old document.
- A withdrawn offering stays readable on old documents and cannot be put on new ones.
- "Available" is the answer now. Only a reservation makes it certain.

## Errors

`OfferingWithdrawn`, `PriceMissing(currency)`, `UnitMismatch`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| CTL-01 | Price changed after quoting | Quotation unchanged |
| CTL-02 | Withdrawn item on a new invoice | `OfferingWithdrawn` |
| CTL-03 | Sold per box, stocked per piece | Converted by the owner's rate, or `UnitMismatch` |
