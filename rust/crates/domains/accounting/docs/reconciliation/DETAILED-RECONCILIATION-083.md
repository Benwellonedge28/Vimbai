# Detailed reconciliation 083
Pinned commit: 2d52888d0b9532e0b9586e251aad44dc9bfca575. Read-only evidence.

## tax_ledger.rs (15001–20000; next 20001; blob 6dd7bab7151b1687656b7060d1582df4a88effe6)
Settlement selects tax account explicitly when ambiguous, falls back from bank to cash on account resolution error, checks current owed amount, posts then returns locally subtracted balance. Preserve explicit selection and noncustodial recording. Do not mask infrastructure failures as absent bank. Bind payment occurrence, currency, beneficiary, obligation, effective date and expected balance revision to execution. Distinguish actual overpayment/advance from invalid proposed allocation; never erase observed payment. Resolve retry before reevaluation; use authoritative receipt and snapshot, not local subtraction under concurrency.

## taxes.rs (15001–20000; next 20001; blob d3f16760b78d8f5818cd7df7d0d7e31c1afd9f1d)
Save validates named predecessors and overlapping intervals but silently drops self edges, follows first matching name with depth 64, updates existing id without visible historical-use guard. Retirement updates end date in place. Preserve effective dating and overlap rejection; use immutable rule revision references from Taxation/Regulatory, stable identities and applicability scope, explicit cycle detection and resource budgets. Historical accounting decisions retain original evidence. Accounting owns mappings and treatment, not tax rule engine. No upstream changes.

## bookkeeping.rs (5001–10000; next 10001; blob 983a9285e96cae8dc042f0d7b786034143fca058)
Petty cash fund stores caller balance; voucher resolves expense and cash independently of fund id, posts before remembering metadata, accepts caller approval field. Bind fund identity to authorised account and currency, verify trusted approval, use ledger-derived balances and receipt-bound metadata. Support nonexpense advances and replenishments. Legacy bank reconciliation scans 4000 journals; protected variant validates chart membership and journal amounts. Preserve protected snapshot capability via Ledger Services; require scope, completeness, watermark and evidence. No duplicate reconciliation engine.

All changes are design requirements, not implemented Rust. Common and Calculations design-only boundary retained.
