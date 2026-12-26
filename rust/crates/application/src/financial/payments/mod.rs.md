# Payments: `src/financial/payments`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

Recording money that moved elsewhere. Vimbai never holds or sends it (ADR-005). The owner is `domains/payments`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `payment_observation.rs` | A payment someone or something reports. |
| `payment_reference_binding.rs` | The provider's or bank's own reference. |
| `receipt_confirmation.rs` | Moves a payment from `Reported` to `Confirmed`, with the evidence. |
| `payment_allocation.rs` | Routes it: customers to `receivables`, suppliers to `payables`, others to the right owner. |
| `refund_observation.rs` | Money returned, tied to the original payment. |
| `settlement_evidence_binding.rs` | The provider's settlement, with its fee. |
| `cash_collection_recording.rs` | Cash received by a named person, until it is banked or handed over. |
| `pos_reconciliation.rs` | A till's sales against cash and card takings, using `pos.rs`. |
| `payment_completion.rs` | Allocated in full, or the remainder explained. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- A payment is recognised by its provider reference. A notice delivered twice is one payment.
- The provider's fee is shown separately. A 100.00 sale settled at 97.00 is 100.00 of income and 3.00 of cost.
- A till that does not agree gives a shortage or surplus with the person and shift. It is not spread over sales.

## Errors

`DuplicateReference(existing)`, `RefundExceedsPayment`, `ConfirmationMissing`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| PMT-01 | Provider sends the same notice twice | One payment |
| PMT-02 | Settlement of 97.00 on a sale of 100.00 | Both figures and the fee |
| PMT-03 | Till short by 5.00 | Shortage recorded against the shift |
| PMT-04 | Refund larger than the payment | `RefundExceedsPayment` |
