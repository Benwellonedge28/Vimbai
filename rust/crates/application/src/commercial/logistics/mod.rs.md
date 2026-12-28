# Logistics: `src/commercial/logistics`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

Getting a shipment through several carriers and borders. The owner is `domains/logistics`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `shipment_coordination.rs` | The whole journey. |
| `shipment_leg_binding.rs` | One part by one carrier. |
| `consolidation_binding.rs` | Several shipments travelling as one. |
| `custody_transfer.rs` | Handing over between carriers. |
| `delivery_coordination.rs` | The last part, and the receiver. |
| `customs_document_binding.rs` | Declarations and permits. |
| `freight_cost_binding.rs` | Cost per leg, shared between consolidated shipments. |
| `shipment_reconciliation.rs` | What left against what arrived, and planned cost against actual. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- A late leg changes the expected time of later ones. It does not cancel them.
- Goods waiting for customs are neither delivered nor lost.
- Shared freight is divided by a stated measure and adds up exactly.

## Errors

`LegMissing`, `ClearancePending`, `CustodyGap(between)`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| LOG-01 | Carrier 1 handed over, carrier 2 did not record it | `CustodyGap`; carrier 1 still responsible |
| LOG-02 | 300.00 shared by weight 1:1:1 | 100.00 each |
| LOG-03 | Stopped at the border | `ClearancePending` |
