# Batch 071 — source reconciliation

Pinned commit `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Read-only excerpts; no Common or Calculations Rust inspected.

## Equity roll-forward
Source: `company_accounting.rs 24501–31000; f56f0f93defb59bef11e718227414676a5c76279`

Observed: Retained earnings and reserve movements are exact but caller supplied. Equity report selects newest capital and earnings, sums all reserve rows, and filters only capital movements by as-of date.

Target: Bind opening and closing to one ledger snapshot, all applicable share classes, effective reserve revisions and committed movements. Preserve exact roll-forward and distinguish missing from zero. Ownership/Equity supply authoritative facts; Accounting owns treatment.

## Dimensional financials
Source: `departments.rs 24501–31000; 2a63eb1888a7938d9a2ace7de585a711fdcc91dc`

Observed: Caller revenue and expenses reused for each department; allocations not visibly filtered by period; cache keyed by start only; headcount hardcoded zero; budget variance compares budget to revenue; fixed KPI thresholds.

Target: Use scoped authoritative snapshot, complete interval, dimensional membership revision, currency, policy and budget version. Separate forecast inputs and actuals. Delegate generic ratios to Common; Costing supplies allocations, Budgeting supplies budgets, Analytics owns recommendations. Cache is disposable, not authority.

## Statement certification
Source: `ifrs_reports.rs 5001–10932; 8d871d6b026b1c41d8b7bef19c02a15997f175ee; EOF`

Observed: Approval checks draft/reviewed then updates status and caller actor; tests preserve five types and note index, unknown report notes empty.

Target: Bind trusted approval to immutable report and disclosure revisions, snapshot and framework. Atomic expected revision; equivalent retry returns original receipt. Unknown report distinct from empty notes. Preserve draft and reviewed workflow, extensible definitions; Reporting renders, Regulatory supplies obligations.

Implementation and adapter atomicity remain unverified.
