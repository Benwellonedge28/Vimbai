# Source reconciliation 082
Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`.

| Source | Blob | Range | Next |
|---|---|---|---|
| payroll.rs | 077e60047c87a447f5d664bfcf186f88b59ad704 | 23001–26235 | EOF |
| trading_account.rs | 06721c1c7279e54b3affa0a2e18608cbfcef2a8e | 5001–7535 | EOF |
| tax_ledger.rs | 6dd7bab7151b1687656b7060d1582df4a88effe6 | 10001–15000 | 15001 |
| taxes.rs | d3f16760b78d8f5818cd7df7d0d7e31c1afd9f1d | 10001–15000 | 15001 |

## Decisions
- Payroll tests reject duplicate references, negative deductions and closed periods; preserve protection, resolve equivalent retries before current policy evaluation, and use explicit correction intents for signed adjustments. Preserve missing-account errors and ordered history.
- Tax ledger closing buckets conserve opening + charged + returned − taken back − paid. Preserve exact arithmetic via Common. Current owed_on scans posted entries without a historical cutoff; require snapshot and effective date. Settlement must record observed payment only, not initiate transfers. Distinguish advances, overpayments and refunds from recoverable input tax. Same day/account/amount is not unique evidence. Use scoped payment identity, obligation allocation and atomic receipt binding. Negative closing is not alone proof of legally reclaimable tax. Do not net unrelated authorities or currencies.
- Taxes save validates named accounts and effective dates, but rate range and sales/purchases vocabulary are fixed. Delegate statutory rate and applicability validation to Taxation; preserve explicit effective intervals and immutable revisions. Traversal ignores absent prerequisites and stops on cycles: fail explicitly on invalid applicable dependency graph. Accounting owns mapping and treatment only.
- Trading account preserves exact cost of goods sold and gross profit. Example net sales 59000, cost 50000, profit 9000, margin 15.25% at two decimals. Zero net sales makes ratio undefined, not zero. Distinguish caller-supplied simulations from actual ledger-backed statements. Replace fixed 500 retrieval with stable pagination and completeness evidence.

No upstream Rust read or repository write. Tests below are specifications, not executed. EOF is an excerpt milestone, not proof of complete audit.
