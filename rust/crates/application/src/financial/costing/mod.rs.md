# Costing: `src/financial/costing`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

What things cost to make or do. The owner is `domains/costing`; methods are in `calculations/cost_accounting`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `cost_collection.rs` | Gather costs for a period from posted entries. |
| `cost_object_binding.rs` | The job, product, service or department being costed. |
| `cost_driver_binding.rs` | What shares out a cost: hours, area, units. |
| `cost_allocation_coordination.rs` | Share overheads out, in a stated order. |
| `job_costing_coordination.rs` | Cost of one job, through `job_costing.rs`. |
| `process_costing_coordination.rs` | Cost per unit in continuous production. |
| `product_costing_coordination.rs` | Cost of a product from its parts and work. |
| `service_costing_coordination.rs` | Cost of delivering a service. |
| `variance_binding.rs` | Actual against standard, from `calculations/variance`. |
| `costing_completion.rs` | Everything shared out adds back to what was collected. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Shares are made with `Money::allocate`, so they add up exactly.
- Costing explains posted costs. It changes the ledger only when Accounting accepts an entry from it, such as for work in progress.
- A driver of zero for every object is refused, not divided by.

## Errors

`NoDriver`, `DoesNotAddBack(difference)`, `StandardMissing`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| CST-01 | 100.00 over three departments equally | 33.34, 33.33, 33.33 |
| CST-02 | No hours recorded anywhere | `NoDriver` |
| CST-03 | Two overheads feeding each other | Method and order stated in the result |
