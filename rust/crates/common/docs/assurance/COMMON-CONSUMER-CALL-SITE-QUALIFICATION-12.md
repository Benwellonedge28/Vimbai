# Batch 239 — Common consumer call-site qualification 12

Baseline: Benwellonedge28/Vimbai 20489782b237c1f0b01303cb5a7a3be3f03eb7d7. Design only.

## Evidence
Billing rust/crates/domains/invoicing/src/billing.rs blob e8bc32b7f16aa1af84c22fb8953a6653f4848b50 characters 9001–14570, complete with previous tranche. Discounts rust/crates/domains/invoicing/src/discounts.rs blob 462992b96a941933bdaa04bec31eef96bf19f011 characters 9001–18000 of 25586; next offset 18001.

## Billing
Proration divides signed price difference times nonnegative remaining days by 30, rounds to two places, emits numeric JSON and always monthly cycle. Invalid and expired dates and disabled proration all yield zero. Five existing tests pin defaults, scoped lookup, quarterly 90 days, fixed prices, invalid-date zero and disabled proration. Preserve legacy fixtures; version quote contract with price evidence, period basis, currency and distinct invalid/disabled/expired states. No platform monetization authority transfer.

## Discounts
Rules list 500; filter_map drops invalid records. Overlap check precedes update/create; atomicity not established. Updates replace fields including created_at. Application uses running balance for eligibility and sequential calculation; optional selection by name; lines omit rule ID/version. Example 1000 with 10 percent then 100 yields 800; reverse yields 810. Require stable ordered rule versions and explicit threshold basis. Date helper checks byte length and separators then slices UTF-8, accepts impossible dates and nonnumeric year; malformed Unicode can panic at non-character boundary (e.g. 2026-é-01 is ten bytes with separators at 4 and 7, but month parsing rejects it; construct a boundary-crossing case such as 2026-01-1é only if length and separator checks pass). More precisely, the checked ASCII separators and string end establish all slice boundaries here, so the suspected UTF-8 panic is not established; do not classify as a confirmed defect. rule_date falls back to date without validation. Require checked canonical dates and explicit fallback policy. Common owns primitives, Invoicing eligibility/order/pricing/migration, Store persistence and scoped retrieval.

## Proposed acceptance tests (not executed)
1. Distinguish invalid, expired, disabled and genuine zero proration; verify signed downgrade and actual period basis.
2. Reproduce historical quote with immutable price version and currency quantization; retain legacy numeric fixtures.
3. Verify ordered 800/810 example, threshold crossing and stable rule ID/version; reject ambiguous names under approved policy.
4. Test impossible dates, nonnumeric year and malformed Unicode date strings; no panic or silent eligibility.
5. Test more than 500 rules, malformed stored rule diagnostics, book isolation and concurrent overlapping declarations; no partial writes on rejection.
6. Preserve historical rule versions and invoice snapshots; do not infer historical order from current records.

## Boundaries
487 canonical contracts and 126 prerequisite routes retained. Common frozen, Accounting independent, Ledger Core unchanged. No source edits, tests run, new edges or gate closures. Remaining discount tail and invoices.rs/lib.rs pending. Policies require approval and executable verification.
