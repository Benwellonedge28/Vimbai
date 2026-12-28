# Reporting: `src/financial/reporting`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

Reports over any dates, at any time, from posted entries. The owners are `domains/accounting` and `domains/reporting`. No report has a "run" step and none owns a figure (ADR-013).

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `report_request.rs` | Which report, dates, comparison and currency. |
| `report_context.rs` | The reader's permission and the checkpoint used. |
| `reporting_scope.rs` | One Book, part of a Book, or a group. |
| `reporting_period_binding.rs` | Any start and end, to the minute. |
| `reporting_checkpoint.rs` | The last entry included, so the report can be produced again. |
| `financial_statements/financial_position.rs` | What is owned and owed on a date. |
| `financial_statements/income_statement.rs` | Income and costs between dates. |
| `financial_statements/comprehensive_income.rs` | The same, with gains that bypass profit. |
| `financial_statements/cash_flow.rs` | Cash in and out. |
| `financial_statements/changes_in_equity.rs` | How the owners' share moved. |
| `financial_statements/trial_balance.rs` | Every account's balance. |
| `financial_statements/disclosures_binding.rs` | Notes required by the Book's standard. |
| `management/performance_report.rs` | Measures the Book chose (ADR-017). |
| `management/budget_comparison.rs` | From `budgeting/budget_actual_comparison.rs`. |
| `management/profitability_binding.rs` | By customer, product or job, from Costing. |
| `management/operational_report.rs` | Quantities and activity from operational parts. |
| `historical/as_of_reporting.rs` | As known on a past day. Different from "for a past period". |
| `historical/historical_snapshot.rs` | A report kept exactly as it was issued. |
| `historical/comparative_reporting.rs` | Two periods side by side, on the same basis. |
| `consolidated/consolidation_binding.rs` | Figures from `consolidation`. |
| `consolidated/consolidated_report.rs` | Statements for the group. |
| `delivery/report_stream.rs` | Rows as they are read. |
| `delivery/report_export.rs` | A file, through Documents. |
| `delivery/report_document_binding.rs` | The issued report as a document with its checkpoint. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Each figure is marked `Committed`, `Pending`, `Provisional`, `Forecast`, `Historical` or `Restated`. Kinds are not added together without saying so.
- "June as we see it now" and "June as we saw it in July" are different questions. The request says which.
- Every report shows its checkpoint and how many entries wait to be posted.
- An issued report never changes. A later one is marked `Restated` and refers to it.

## Errors

`PeriodInvalid`, `CheckpointUnavailable`, `StandardNotSet`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| RPT-01 | 09:00 to 10:00 today | Answered |
| RPT-02 | Entry back-dated into June, made in August | In "now", absent from "as seen in July" |
| RPT-03 | Two unposted entries | Figure with two entries named as waiting |
| RPT-04 | Same checkpoint asked twice | Identical |
| RPT-05 | Position does not balance | Refused with the difference; not adjusted |
