# Examples: `examples`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../APPLICATION-DESIGN.md).

## Purpose and scope

Short programs that run. Each uses only operations that exist; an example for something not built is not written until it is.

## Files

| File | What it does |
| --- | --- |
| `record_transaction.rs` | Record a cash expense and print the receipt. |
| `issue_invoice.rs` | Draft, issue and show an invoice. |
| `process_purchase.rs` | Order, receive, match and record a supplier's bill. |
| `receive_inventory.rs` | Take in a delivery that is two items short. |
| `complete_transport_service.rs` | A trip with fares, and cash handed in short. |
| `acquire_asset.rs` | Buy a van on credit. |
| `execute_depreciation.rs` | Charge a month, then again, and show `AlreadyDone`. |
| `prepare_payroll.rs` | Prepare and review a run without committing it. |
| `request_financial_statement.rs` | An income statement for part of a month. |
| `import_document.rs` | Bring in a bill and accept its suggested entry. |
| `execute_offline_operation.rs` | Record a sale offline and connect afterwards. |
| `recover_interrupted_operation.rs` | Stop a posting half way and resume it. |
| `delegate_calculation.rs` | Run a net present value through the calculation door. |

## Rules

- Data is invented and lives in memory. An example never needs an account, a key or a network.
- Each prints what a person would want to know, and ends with an error code if something is wrong.
- They are built and run in CI, so they cannot go out of date.

## Errors

None.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| EXA-01 | Run every example | All finish without an error |
| EXA-02 | Search for private or internal functions | None used |
