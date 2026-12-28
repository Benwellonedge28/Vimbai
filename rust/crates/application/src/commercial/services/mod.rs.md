# Services: `src/commercial/services`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

Selling work rather than goods. No separate domain exists; orders belong to `domains/sales` and cost to `domains/costing`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `service_order_binding.rs` | What was ordered, and on what terms. |
| `service_delivery_binding.rs` | Hours or tasks done. |
| `service_acceptance.rs` | The customer agrees it was done. |
| `service_cost_binding.rs` | Cost of doing it. |
| `service_invoice_binding.rs` | Invoice as agreed: per hour, fixed or per period. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Work done but not yet invoiced is visible as such.
- Hours already invoiced cannot be invoiced again.
- Refused work is not deleted. It is marked refused with the reason.

## Errors

`AcceptanceRequired`, `HoursAlreadyInvoiced`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| SRV-01 | 10 hours done, 6 invoiced | 4 shown as not invoiced |
| SRV-02 | Those 6 selected again | `HoursAlreadyInvoiced` |
