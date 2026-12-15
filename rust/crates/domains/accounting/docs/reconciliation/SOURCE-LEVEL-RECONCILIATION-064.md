# Source reconciliation 064

Pinned commit: 2d52888d0b9532e0b9586e251aad44dc9bfca575. Read-only excerpts, not executed tests.

| Source | Blob | Characters inspected | Next offset |
|---|---|---|---|
| facts.rs | a695b39eb030e78d169dd4c7f938b6527d2e79a0 | 11501–18000 | 18001 |
| cashbook.rs | 8e98c1e6add281662bbd5816cf65f3da6ed21677 | 31001–37500 | 37501 |
| periods.rs | 2d2afa96bc81e0bc0dd7dd28d484d383a4c75fe3 | 5001–11500 | 11501 |

## Facts
Preserve rehearsal, positive amount validation, account resolution, and settlement rather than duplicate revenue or expense. Fixed KINDS and mandatory money account constrain noncash facts. Customer/date and vendor/date references cannot distinguish independent settlements. A rehearsal must bind policy revision, evidence and snapshot; execution revalidates rather than trusting the preview. A name match is a proposal, not proof. Require durable receipt before posted=true; null journal ID cannot establish commitment. Allocate excess separately according to policy. Use canonical Common event references and Money; do not create competing event primitives.

## Cash positions
cash_position echoes as_of_date but reads current_balance, lists 1000 accounts and sums by account type and currency. Earlier entry_fields converts to book currency, so the denomination of current_balance needs verification before currency grouping. Never relabel functional currency amounts as original currency. Use ledger-service snapshot positions with explicit denomination and conversion evidence; preserve account/type/currency views. cash_position_history scans 10000 entries, starts zero, lacks posted filter, groups by date substring. Distinguish interval net movement from actual balance; derive opening from authoritative snapshot and use Common calendar contract. Preserve exact debit/credit arithmetic and stable daily aggregation. No new balance engine.

## Periods
prepare_close permits same-month closure despite wording about completed months; explicit policy must determine eligibility. period_listing open_from is after latest closed month, not necessarily earliest open date when gaps exist. Preserve protected_period_listing and prepare_protected_change. reopen requires reason and non-earlier date, updates existing record and leaves entries unchanged. Require trusted actor, expected revision, immutable decision evidence, atomic posting/closure preconditions through established execution boundary. first_day_after slices strings directly; validate canonical period identifiers before use, delegate calendar semantics to Common. Fixed 4000 record scan cannot establish complete closure state. No mandatory close to query. Distinguish effective, recording and decision time.

## Authority and migration
Accounting owns recognition, treatment and period policy; Common owns primitives and calendar; Ledger Core owns validation, Ledger Services authoritative reads, adapter durable execution. No upstream implementation inspection or changes. Existing APIs retained until caller migration verified. All findings are excerpt-based; adapter atomicity and full call graph remain unverified.
