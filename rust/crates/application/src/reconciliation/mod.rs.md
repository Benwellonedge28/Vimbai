# Reconciliation: `src/reconciliation`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Comparing two records of the same thing, and following each difference to its end.

## Files

| File | What it does |
| --- | --- |
| `reconciliation_request.rs` | Which two sides, which period and how close is close enough. |
| `reconciliation_context.rs` | The checkpoint on each side. |
| `reconciliation_plan.rs` | How items are paired: by reference first, then by amount and date. |
| `reconciliation_result.rs` | Matched, only on one side, and different. |
| `financial/ledger_reconciliation_binding.rs` | A detailed ledger against its control account. |
| `financial/bank_reconciliation_binding.rs` | Through `financial/banking`. |
| `financial/receivable_reconciliation_binding.rs` | Through `financial/receivables`. |
| `financial/payable_reconciliation_binding.rs` | Through `financial/payables`. |
| `operational/document_reconciliation.rs` | Documents without entries, and entries without documents. |
| `operational/inventory_reconciliation_binding.rs` | Through `commercial/inventory/financial`. |
| `operational/transport_reconciliation_binding.rs` | Through `commercial/transport/financial`. |
| `operational/external_operation_reconciliation.rs` | What was sent to a provider against what it reports. |
| `operational/incomplete_operation_reconciliation.rs` | Operations left pending or uncertain too long. |
| `resolution/discrepancy_binding.rs` | One difference: amount, age and who is looking at it. |
| `resolution/correction_coordination.rs` | Put it right through the owner, with approval if needed. |
| `resolution/resolution_evidence.rs` | How it was settled, or why it was accepted. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Comparing never changes either side.
- Two differences that cancel out are two differences. The total alone is not enough.
- "Close enough" is a setting with a limit, and what it hides is counted and shown.
- A difference stays open until it is resolved. A new month does not clear it.

## Errors

`CheckpointsDiffer`, `AmbiguousMatch(candidates)`, `ToleranceMissing`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| RCN-01 | +10.00 and -10.00 | Two differences, though the total agrees |
| RCN-02 | One payment fits two invoices | `AmbiguousMatch`; a person chooses |
| RCN-03 | Run again with nothing changed | Same result; no new records |
