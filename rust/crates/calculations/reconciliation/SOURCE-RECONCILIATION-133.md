# Source reconciliation 133 — Ratios Statements

Pinned source commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Eight files retrieved to EOF through repository context; targeted excerpts inspected, not exhaustive semantic review.

| Source (ratios_statements/src/) | Blob SHA | Evidence and required disposition |
|---|---|---|
| ratios.rs | 8bd9b5e69987b84683bf9163ac6256d2443257ae | EBIT defaults to net income; market cap defaults to equity times three; fixed score thresholds. Require evidence and canonical ratios. |
| ledger_controls.rs | 56c52007f10e830d7c31a0073b83c4589239388f | Coverage ratio zero denominator branches; canonical Financial Math; inspect exact branch semantics before migration. |
| trial_balance.rs | 07550b71da04566028ad604d25b71071bc2c6347 | Missing numeric values default zero; generate/validate/adjusted interfaces. Ledger Core retains authoritative integrity; Accounting owns adjustments; pure residual only. |
| statements.rs | 05029f6df182b533871e4a106ae0cc27dac6398d | Missing statements default empty; fixed health scoring. Accounting and Reporting own preparation; preserve missingness. |
| income_statement.rs | 057e69bafc01095526e1c949adaca6924dbadff9 | Tax computed on positive pretax profit; require authoritative tax treatment, not a universal tax formula. |
| trading_account.rs | 02ea62d83cd14a1c43d031308f21473440b911f6 | Gross profit percentage zero-denominator branch; preserve arithmetic via canonical API. |
| interim_reporting.rs | e2b5e31f6e2c0b3fbb940aa667da739ae15ec975 | Default STANDARD_TAX_RATE; require supplied applicable rate. |
| segment_reporting.rs | 52c97c1d03d1c337e80e09a017f84e01eba4219b | Local rounding, zero denominator branches, generated segment identifiers; Accounting/Reporting own classification and presentation. |

## Acceptance fixtures
- Equity 500000 with absent market cap: unavailable, not 1500000. Missing EBIT remains missing.
- Debits 10000+5000, credits 12000+3000: residual zero, not proof of ledger integrity. Use exact Money; no posting or adjustment authority in Calculations.
- Zero denominator: typed undefined result; no invented ratios. Preserve signed inputs and explicit rounding.
- Missing statutory rate: explicit missing input, not default rate.

## Migration gates
Retain all interfaces until canonical APIs, consumers, exact numerical equivalence and error semantics are verified. No changes to Common, Domains, Ledger Core or repository source. OVL-059, 069, 071, 072, 073, 116, 210 remain open; no Rust tests executed. Ratios Statements remains transitional. Source retrieval 151/179; package 8/16. Next: comparative, consolidation, investor_metrics, lib, management_accounts, management_pack, ratio_analysis, working_capital.
