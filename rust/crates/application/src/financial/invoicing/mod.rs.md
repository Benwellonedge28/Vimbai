# Invoicing: `src/financial/invoicing`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

From draft invoice to finished invoice. The owner is `domains/invoicing/src/invoices.rs`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `invoice_preparation.rs` | A draft from an order, a delivery or by hand. |
| `invoice_validation.rs` | Customer, lines, tax details and currency are complete. |
| `invoice_approval.rs` | Approval, when the Book asks for it. |
| `invoice_issuance.rs` | Gives the number and the date. From here the content is fixed. |
| `tax_binding.rs` | Tax per line, from Taxation. |
| `receivable_binding.rs` | The debt created, through `receivables`. |
| `credit_note_coordination.rs` | Reduce or cancel an issued invoice. |
| `debit_note_coordination.rs` | Increase one. |
| `document_delivery.rs` | Send it, through `documents/distribution`. |
| `invoice_completion.rs` | Issued, recorded and linked. Delivery is reported beside it. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- An issued invoice is never edited. It is corrected with a credit or debit note.
- Numbers come from Documents and are given at issue, so an abandoned draft uses none.
- Issuing is not the same as earning. Accounting decides when revenue is recognised, and it may be later.
- Failing to send does not undo issuing.

## Errors

`InvoiceAlreadyIssued`, `ApprovalRequired`, `TaxDetailMissing(field)`, `CreditExceedsInvoice`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| INV-01 | Issue pressed twice | One number, one debt |
| INV-02 | Year's subscription invoiced in January | Revenue spread as Accounting says, not all in January |
| INV-03 | Edit an issued invoice | `InvoiceAlreadyIssued`, offering a credit note |
| INV-04 | Email address fails | Invoice stands; delivery shown as failed |
