# Detailed ledger execution reconciliation — 040

Baseline commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Read-only source excerpts, offsets 55001–65000, ledger_book.rs blob `b731637df0705af6ef46e90deb17a36e310a53f0` and subsidiary_journals.rs blob `2ec9182d9e74ad57acaba8532a9bb11b6a430ba0`.

## Subsidiary positions
`receivables_ledger` and `payables_ledger` each list 2000 records, sum original totals as outstanding and emit zero paid. Payables reads purchases journal rather than all authoritative obligations. `document_status` uses days since invoice >30; `days_between` maps invalid dates to zero. Replace these with policy-bound views of authoritative obligations and committed allocations, including credits, discounts, reversals, FX and as-of cutoffs. Preserve identifiers, filters, counts and exact totals; names must come from authoritative counterparty evidence. Do not duplicate operational settlement administration or ledger aggregation. Distinguish missing evidence from zero.

## Asset positions
`fixed_assets_ledger` lists 5000 current records and totals only status active. The comment explicitly says the requested date is not used to cut the register. Require historical asset evidence and Accounting recognition criteria; preserve disposal rows separately. If history is unavailable, return an explicit unavailable historical result, never relabel current figures. Assets owns register; Accounting owns financial treatment.

## Integrity and correction
`reversal_posting` swaps exact amounts, defaults date to original and uses Manual and -R suffix. Preserve exact inverse and explicit dates, delegate reversal integrity to Core, bind correction identity and policy to original receipt. `delete_entry` falls back on any error and permits deletion of non-posted journal rows; distinguish not found from failure and protect committed records irrespective of mutable labels. `journal_stamp_matches` and `verify_journal_snapshot_at` support exact and legacy encodings, substitute genesis for missing predecessor, and delegate digest chain checking. Preserve historical encodings, require explicit genesis and authoritative snapshot completeness/head evidence; never certify a truncated valid prefix as whole history. No rehashing history.

## Snapshot reporting
`SnapshotReport` supports account ledger/activity/postings, general ledger, trial balance, income statement, balance sheet and cash flow. It validates lines via existing Core delegation. Preserve all eight operations; bind authorised chart, journal and cash account snapshots to the same scope and watermark, distinguish line validity from commitment and completeness, use Ledger Services for query orchestration and Accounting for statement semantics. Extend by validated report definitions, not consumer dispatch.

## Limits
These are excerpt findings and proposed design requirements, not implementation or adapter verification. Common and Calculations Rust files were not inspected. No repository changes. Full source and caller audit remains open.
