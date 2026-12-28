# Procurement: `src/commercial/procurement`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

From needing something to having paid for it. The owner is `domains/procurement`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `requisition.rs` | Someone asks for something. |
| `requisition_approval.rs` | Someone else agrees, within budget. |
| `request_for_quotation.rs` | Ask suppliers for prices. |
| `supplier_quotation.rs` | Record what each answered. |
| `quotation_evaluation_binding.rs` | The comparison and the reason for the choice. |
| `purchase_order.rs` | The order, with agreed quantities and prices. |
| `purchase_order_approval.rs` | Approval of these exact terms. |
| `goods_receipt.rs` | Match a delivery to order lines. Stock itself is received by `inventory/receiving`. |
| `service_receipt.rs` | Someone confirms the service was done. |
| `supplier_invoice.rs` | Capture the supplier's invoice and pass it to matching. |
| `matching/matching_coordination.rs` | Choose the kind of match the Book asks for and run it. |
| `matching/two_way_matching_binding.rs` | Order against invoice, for services and small purchases. |
| `matching/three_way_matching_binding.rs` | Order, receipt and invoice. |
| `matching/discrepancy_resolution.rs` | What to do about a difference: accept, ask for credit, or wait for the rest. |
| `matching/approval_binding.rs` | Who may accept a difference of this size. |
| `settlement/payment_authorization_record.rs` | Permission to pay. Recording it pays nobody. |
| `settlement/external_payment_observation.rs` | Evidence that it was paid. |
| `completion/procurement_completion.rs` | Everything ordered is received or cancelled, invoiced and settled. |
| `completion/procurement_evidence.rs` | The whole trail for an auditor. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

### Do not create these

The master names them, but another file does the job. Building both would give two owners for one thing.

| Named in the master | Use instead |
| --- | --- |
| `settlement/payable_reconciliation.rs` | [`src/financial/payables/payable_reconciliation.rs`](../../financial/payables/mod.rs.md) |

## Rules

- Nobody approves their own request or order. Security enforces this; the use case always asks.
- An order that changes after approval needs approval again.
- Quantities are matched to what was accepted, not what was delivered. Rejected goods are not paid for.
- An allowed difference is a setting: an amount, a percentage or both. The smaller applies.

## Errors

`SelfApproval`, `ApprovalStale`, `NotMatched(differences)`, `OverReceipt`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| PRC-01 | Ordered 100, received 90, invoiced 100 | Held; 10 not matched |
| PRC-02 | Price up 1%, 2% allowed | Passes, difference recorded |
| PRC-03 | Requester approves own order | `SelfApproval` |
| PRC-04 | Second invoice for goods already invoiced | Nothing left to match; held |
| PRC-05 | Permission to pay recorded | Bill still unpaid until payment is observed |
