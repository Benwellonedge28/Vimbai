# Moving to Vimbai: `src/migration`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Bringing in books from another system, a spreadsheet, a database or paper.

## Files

| File | What it does |
| --- | --- |
| `migration_request.rs` | From where, which period, and into which Book. |
| `migration_context.rs` | The day old records stop and Vimbai begins. |
| `migration_plan.rs` | What will be made, for approval before anything is. |
| `ingestion/digital_import.rs` | An export from another accounting system. |
| `ingestion/spreadsheet_import.rs` | A sheet, with its columns named by the person. |
| `ingestion/document_import.rs` | Scanned bills and statements. |
| `ingestion/database_import_binding.rs` | A database, through Integrations, read-only. |
| `ingestion/hard_book_ingestion.rs` | Photographs of handwritten books, page by page. |
| `mapping/account_mapping_binding.rs` | Their accounts to ours, by purpose. |
| `mapping/identity_mapping_binding.rs` | Their customers and suppliers to ours. |
| `mapping/currency_mapping_binding.rs` | Their currency codes, including old ones. |
| `mapping/classification_mapping_binding.rs` | Their categories. |
| `validation/source_validation.rs` | The source adds up by itself. |
| `validation/duplicate_resolution.rs` | Records that appear twice, or are already here. |
| `validation/balance_verification.rs` | Balances after import equal balances before. |
| `validation/migration_review.rs` | A person sees totals and differences, and agrees. |
| `commitment/opening_balance_binding.rs` | Opening balances, through Accounting. |
| `commitment/historical_record_binding.rs` | Older records kept for reading, not posted. |
| `commitment/migration_commitment.rs` | Post what was agreed, in batches that can be resumed. |
| `commitment/migration_receipt.rs` | What came in, from which file, with its hash. |
| `reconciliation/source_target_reconciliation.rs` | Old and new, account by account. |
| `reconciliation/migration_completion.rs` | They agree, or the differences are accepted by name. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Either opening balances or full history, for one account and period. Never both, or it counts twice.
- Every imported record can be followed to its file and row, or its page and line.
- A handwritten figure that cannot be read with certainty is asked about. It is not guessed.
- The source is never changed.
- Importing the same file again adds nothing.
- `.vbook` files are not migration. They go through `books/portability`.

## Errors

`SourceDoesNotBalance(difference)`, `Unmapped(items)`, `AlreadyImported`, `WouldCountTwice`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| MIG-01 | Opening balances and the same year's history | `WouldCountTwice` |
| MIG-02 | Stopped at row 40,000 of 100,000 | Resumes; 100,000 in total |
| MIG-03 | Old trial balance is out by 3.00 | Reported; not hidden in a suspense account without asking |
| MIG-04 | Digit unclear on page 12 | Asked, with the picture |
