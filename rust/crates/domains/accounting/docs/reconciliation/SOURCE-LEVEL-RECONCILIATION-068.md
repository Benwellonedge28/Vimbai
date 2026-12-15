# Batch 068 — entity, equity and dimensional accounting

Baseline: 2d52888d0b9532e0b9586e251aad44dc9bfca575. Read-only source excerpts; not runtime verification.

## Evidence
- balance_sheet.rs, blob 5fcb0906191387b70830a61a4b7bcedce502d8b7, offset 11501 to EOF 11520: final assertion of latest-sheet test. Retain historical retrieval compatibility; recorded-last is not effective-date selection.
- company_accounting.rs, blob f56f0f93defb59bef11e718227414676a5c76279, offsets 5001–11500: create returns equity account proposals, not evidence of registration. Defaults IFRS/USD. Update mixes keep and empty-on-omission fields. Shareholder registration creates then recalculates percentages using i64 sum and f64 division over first 1000 records, sequential writes. Paid-up capital multiplies Money by issued count.
- departments.rs, blob 2a63eb1888a7938d9a2ace7de585a711fdcc91dc, offsets 5001–11500: cost-centre proposal; update deletes then recreates; hierarchy traversal bounded by retrieved row count, no explicit visited-set error; allocation rule defaults headcount/direct, percentage f64 default zero, stores custom formula.

## Normative reconciliation
Accounting consumes versioned entity, ownership, equity and organisational facts; it does not maintain competing operational registers. Distinguish account proposals, resolved accounts and committed chart changes. Resolve functional currency and framework from authorised policy and evidence, not implicit defaults. Explicit patch semantics distinguish absent, clear and replace. Preserve stable identities, effective intervals and recording revisions. Ownership quantities and proportions use declared exact Common contracts; missing APIs are dependency gaps, not permission to duplicate. Ownership snapshots must be complete and scoped by instrument/class, effective date, recording watermark and rights; economic, voting and control interests are not interchangeable. Capital recognition uses verified issuance/payment facts and policy; proposed capital is not committed equity. Preserve exact paid-up amount calculation through authoritative numerical contracts.

Dimensions use stable scoped references, effective-dated hierarchy edges, explicit cycle and missing-parent outcomes, completeness and access filtering. Do not delete/recreate identities. Costing owns operational allocation; Accounting owns recognition and financial classification of allocated costs. Consume approved allocation evidence, exact weights and residual treatment; custom formulas must be validated/versioned by their authoritative owner, not executed as arbitrary code. No independent ledger, ownership registry or costing engine. Financial statements use authoritative snapshots; latest recorded statement is a separate query from effective-date or knowledge-date selection.

## Verification gates
Preserve legacy API shapes through adapters with explicit provenance and outcome status. Resolve all upstream contracts before implementation; no Common/Calculations Rust read or changes. Company and departments next offset 11501; balance sheet EOF. Fixtures are specifications only.
