# Source-level reconciliation — batch 024
Pinned commit: 2d52888d0b9532e0b9586e251aad44dc9bfca575. Accounting Rust only. No upstream implementation inspected.

| Source | Blob | Coverage |
|---|---|---|
| facts.rs | a695b39eb030e78d169dd4c7f938b6527d2e79a0 | first 6500 of 36363 characters |
| periods.rs | 2d2afa96bc81e0bc0dd7dd28d484d383a4c75fe3 | first 6500 of 20823 |
| fx_settlement.rs | c68fd16c731f9fb9084ce776e5283556419a0714 | first 6500 of 20852 |
| ageing.rs | 82d502fa6899e2e6645a6b677322f131e90ca148 | complete 4232 |

## F024-01 Facts
Preserve spent/received, rehearsal, chart matching, exact match precedence and explicit ambiguity. Fixed KINDS and English joining words must not define the universal event model. Translate legacy requests at compatibility boundary; resolve canonical Common event references and accounting policies. Do not infer revenue from every receipt or expense from every payment. Test loan receipts, capital contributions, transfers, asset acquisitions, refunds and ambiguous names. No posting on ambiguous evidence. Verify remaining bodies and callers before migration.

## F024-02 Periods
Preserve period_of, last_day_of, closed_months, close_period, list_periods and protected_period_listing. Delegate calendar arithmetic to Common design contract; missing API blocks migration. Existing 4000 row list can truncate; use authoritative complete snapshot pagination. Existing close check compares months, permitting same-month close despite message saying once over; decide early closure policy explicitly. Caller supplied closed_by is not trusted actor evidence. Check-then-create requires authoritative atomic uniqueness and revision protection; inspect protected paths before concluding exposure. Preserve reopen history and continuous reporting without mandatory closure.

## F024-03 FX settlement
Preserve settled, settled_on, DocumentSide and settlement account purposes. Existing named() maps all unrecognised values to Receivable; new typed interface rejects unknown and distinguishes missing from invalid. Legacy missing-side default may remain only where explicitly versioned and unambiguous. Preserve Common fx difference delegation and opposite payable/receivable gain direction. Validate authoritative carrying value, payment evidence, currency and allocation; do not trust arbitrary caller amounts for commitment. Verify remaining posting body before claims about atomicity.

## F024-04 Ageing
Complete file reviewed including tests. Shared private module prevents duplicate bands and date checks. Preserve due-today not late, four legacy bands and void aliases through compatibility. New policy supplies ordered nonoverlapping intervals, open-ended final band, version and as-of context. Reject gaps/overlap unless explicitly defined as excluded. Delegate dates and exact numeric operations to Common where available; no upstream changes. Canonical document status must come from owning domain. Preserve least() semantics and exact wire amounts; check declared Common comparison API before replacing helper.
