# Assets: `src/financial/assets`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

From buying an asset to disposing of it. The owner is `domains/assets`; the register is `fixed_assets_register.rs`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `acquisition.rs` | Register an asset together with the bill or payment that acquired it. |
| `capitalisation.rs` | Decide with Accounting whether a cost is an asset or an expense, by the Book's threshold. |
| `depreciation.rs` | Charge one period for one asset or all of them. The same use case serves a person and the monthly rule. |
| `amortisation.rs` | The same for intangible assets. |
| `impairment.rs` | Reduce an asset to what it is worth, with evidence. |
| `revaluation.rs` | Change to a new value, with the valuer and date. |
| `transfer.rs` | Move between departments or places. Within one Book there is no profit or loss. |
| `disposal.rs` | Sell, scrap or lose. Charges depreciation up to the date first, then posts the gain or loss. |
| `lease_coordination.rs` | Start, change or end a lease with its asset and its liability. |
| `asset_document_binding.rs` | Purchase papers, title, photographs, valuation. |
| `payable_binding.rs` | The supplier bill for an asset bought on credit. |
| `accounting_binding.rs` | The treatment and receipt from Accounting. |
| `asset_operation_completion.rs` | The register and the ledger agree on this asset. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Depreciation for a period is charged once per asset. The register refuses a second charge and the answer is `AlreadyDone` for that asset.
- A charge is finished only when it is in the ledger. The register row and the journal are two steps of this one use case: `depreciate` in the register, then `post_month` in `domains/accounting/src/depreciation.rs`. Today the monthly rule does the first and not the second.
- One asset that cannot be charged does not stop the others.
- A disposed asset accepts no further charge.
- Buying on credit makes one asset, one payable and one journal, not two journals.

## Errors

`AssetDisposed`, `PeriodBeforeAcquisition`, `UsefulLifeMissing`, `ProceedsUnknown`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| AST-01 | Ten vans, one refused | Nine charged, one named, `PartiallyCompleted` |
| AST-02 | Same month charged by a person and by the rule at once | One charge per asset |
| AST-03 | Sold mid-month for more than its book value | Part-month charge, then the gain |
| AST-04 | No assets | `NoWork` |
| AST-05 | Monthly rule runs on a Book with one van | One register row and one journal for the same amount |
