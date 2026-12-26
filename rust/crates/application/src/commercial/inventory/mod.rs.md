# Inventory: `src/commercial/inventory`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

What happens around stock: receiving, sending, moving, counting, and the accounting that follows. Quantities, batches, custody and valuation belong to `domains/inventory`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `receiving/expected_receipt.rs` | What should arrive, from an order or a transfer. |
| `receiving/goods_receipt.rs` | Take goods into stock: quantity, batch, place, who received them. |
| `receiving/inspection_binding.rs` | Accepted, rejected or waiting for inspection. |
| `receiving/receipt_discrepancy.rs` | Short, over, damaged or wrong. |
| `fulfilment/reservation_binding.rs` | Hold stock for an order. |
| `fulfilment/allocation_binding.rs` | Which batch or place it will come from. |
| `fulfilment/picking_binding.rs` | What was actually taken from the shelf. |
| `fulfilment/packing_binding.rs` | Which package it is in. |
| `fulfilment/goods_issue.rs` | Stock leaves. Quantity falls and cost follows. |
| `fulfilment/dispatch_binding.rs` | Handed to Transport or a carrier. |
| `transfers/stock_transfer.rs` | Move between two places of the same business. |
| `transfers/transfer_dispatch.rs` | It left the first place. |
| `transfers/transfer_receipt.rs` | It reached the second. |
| `transfers/transfer_reconciliation.rs` | Sent against received; the difference is explained. |
| `control/stocktake_coordination.rs` | Count, compare, review, adjust. |
| `control/stock_adjustment.rs` | Correct a quantity, with a reason. |
| `control/loss_coordination.rs` | Theft, damage or expiry, with evidence and any insurance claim. |
| `control/quarantine_binding.rs` | Hold stock that must not be used. |
| `control/recall_coordination.rs` | Find where a batch went, and tell the holders. |
| `financial/inventory_valuation_binding.rs` | Value by the Book's method. |
| `financial/cost_recognition_binding.rs` | Cost of what was sold or used. |
| `financial/landed_cost_binding.rs` | Freight, duty and insurance added to cost. |
| `financial/write_down_binding.rs` | Stock worth less than it cost. |
| `financial/inventory_reconciliation.rs` | Stock value against the ledger account. |
| `documents/stock_document_binding.rs` | Goods-received note, stock card or count sheet. |
| `documents/movement_document_binding.rs` | Transfer or issue note. |
| `documents/inventory_evidence.rs` | Photographs, temperature logs, signatures. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Two people taking the last item: one succeeds. The owner decides under its own lock; checking first here is not enough.
- Stock on the way belongs to neither shelf and is still owned by the business.
- During a count, movements continue. The comparison uses the quantity expected at the moment of counting, not at the end.
- Freight that arrives after some stock was sold is split between stock left and cost of sales.
- Negative stock is allowed or refused by a setting. When allowed, it is shown as something to fix.

## Errors

`InsufficientStock(available)`, `BatchExpired`, `InQuarantine`, `CountChanged`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| STK-01 | One left, two issues at once | One succeeds; one `InsufficientStock` |
| STK-02 | Sent 50, received 48 | 2 unexplained, still in transit |
| STK-03 | Sale during a count | No false shortage |
| STK-04 | Recall of batch B7 | Every holder listed, including part quantities |
| STK-05 | Transfer inside one Book | No profit |
