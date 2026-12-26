# Sales: `src/commercial/sales`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

From quotation to a paid, finished sale. The owner is `domains/sales`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `quotation_coordination.rs` | Prepare and send a price that holds until a date. |
| `quotation_acceptance.rs` | The customer accepts one exact version. |
| `sales_order_coordination.rs` | Record the order and ask Inventory to reserve. |
| `fulfilment_coordination.rs` | Send all or part of it. |
| `delivery_confirmation.rs` | Evidence that the customer received it. |
| `invoice_coordination.rs` | Invoice what was delivered, or as agreed, through `financial/invoicing`. |
| `sales_return.rs` | Goods back: Inventory receives them, Invoicing credits them. A returned item is not automatically fit for sale. |
| `sales_completion.rs` | Delivered, invoiced, and paid or on agreed credit. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

### Do not create these

The master names them, but another file does the job. Building both would give two owners for one thing.

| Named in the master | Use instead |
| --- | --- |
| `receivable_coordination.rs` | [`src/financial/invoicing/receivable_binding.rs`](../../financial/invoicing/mod.rs.md) |
| `receipt_observation.rs` | [`src/financial/payments/payment_observation.rs`](../../financial/payments/mod.rs.md) |
| `receipt_allocation.rs` | [`src/financial/receivables/receivable_allocation.rs`](../../financial/receivables/mod.rs.md) |
| `credit_note_coordination.rs` | [`src/financial/invoicing/credit_note_coordination.rs`](../../financial/invoicing/mod.rs.md) |
| `refund_observation.rs` | [`src/financial/payments/refund_observation.rs`](../../financial/payments/mod.rs.md) |

## Rules

- The price accepted is the price invoiced, even if the catalogue has changed.
- A part delivery leaves the rest on order. The customer is invoiced only for what the agreement allows.
- A cash sale is one act for the person: sale, stock, money and receipt together.

## Errors

`QuotationExpired`, `CreditLimitReached`, `NothingToInvoice`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| SAL-01 | 10 ordered, 6 sent | 6 invoiced, 4 still on order |
| SAL-02 | Accepted after its end date | `QuotationExpired` |
| SAL-03 | Damaged item returned | Credited; held apart, not back in stock for sale |
| SAL-04 | Cash sale repeated after a lost answer | One sale |
