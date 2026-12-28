# Manufacturing: `src/commercial/manufacturing`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

Turning materials into products. The owner is `domains/manufacturing`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `production_order_binding.rs` | What to make, how many, by when. |
| `bill_of_materials_binding.rs` | The recipe revision used. |
| `material_requirement_binding.rs` | What is needed, and what is short. |
| `material_issue.rs` | Materials leave stock and enter production. |
| `material_return.rs` | Unused materials go back. |
| `production_progress_binding.rs` | How far along it is. |
| `work_in_progress_binding.rs` | Value of unfinished work. |
| `production_completion.rs` | Good units made, and units lost. |
| `finished_goods_receipt.rs` | Products enter stock at their cost. |
| `joint_product_binding.rs` | Several main products from one process. |
| `byproduct_binding.rs` | Minor products with some value. |
| `scrap_binding.rs` | Waste, normal or not. |
| `production_cost_binding.rs` | Materials, work and overhead, from Costing. |
| `manufacturing_reconciliation.rs` | Materials in equal products, scrap, returns and what is unfinished. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- An order keeps the recipe revision it began with.
- Normal waste is part of product cost. Abnormal waste is a loss. The owner draws the line.
- Finishing 90 of 100 leaves an open order or closes it short. A person chooses.

## Errors

`MaterialShort(items)`, `RecipeChanged`, `YieldExceedsInput`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| MFG-01 | Recipe revised half way | The order finishes on the old one |
| MFG-02 | 100 kg in; 90 out, 6 scrap, 2 returned | 2 kg unexplained, reported |
| MFG-03 | Two joint products | Cost split by the Book's method, adding up exactly |
