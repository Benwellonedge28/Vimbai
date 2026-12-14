# Source reconciliation 134 — Ratios Statements

Pinned source commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Repository context `26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f`. Eight files retrieved to EOF; targeted inspection, not exhaustive semantic review.

| File under ratios_statements/src | Blob SHA | Evidence and design requirement |
|---|---|---|
| comparative.rs | 77e1b1cef492ff9cddeaac78ea3af99c574449f9 | generate_periods uses BASE_REVENUE and fixed 5% increment; synthetic scenarios must be labelled and isolated from actuals. Validate zero baseline, delegate CAGR and variance. |
| consolidation.rs | c0e7e953d78f6bd68315d05da4b080478d8d5187 | Missing revenue 2m, profit 300k, assets 5m, liabilities 2.5m; ownership-weighted revenue/profit and averaged NCI; separate NCI defaults profit 500k equity 2.5m; goodwill bases 6m and 1.5m. Require actual evidence, full balances for controlled entities under full consolidation, per-entity NCI; Accounting owns treatment. |
| investor_metrics.rs | 7edd4b40e7dba4c42ad07faede36e418d2cdac81 | Local DuPont, turnover, CROIC, EVA, EPS; 365-day assumption; Money parse failure zero. Delegate generic math, protect EPS specialist capability until equivalent. |
| lib.rs | f3edc1c6d0a2f3bf43921097db029662ba82cef5 | JSON wrappers include trial balance and management; numeric conversion fallback zero. Preserve signatures pending consumer verification. |
| management_accounts.rs | 04bb38b9a4179d02d7ab46dfe984c485ca38bc88 | Numeric defaults and local ratios; Accounting/Reporting own statements, Common owns arithmetic. |
| management_pack.rs | cbb4a1a2d58d7e56efbe141b50fa4d2d29a2664b | Default revenue 10m, KPI 90/100 thresholds, malformed inputs zero. Explicit scenario inputs and Analytics policy. |
| ratio_analysis.rs | 559627fd846597c894e236bd6f75881e66e4404e | Market cap equity times three, missing peer metrics zero, first exact-match percentile fallback index zero. Common Statistics explicit tie/rank convention and missingness; Market Data observations. |
| working_capital.rs | 3f82e6ca58fd64e7f029a746f34be29f26c786ad | Fixed 365 days in one path, supplied days in another, fixed 60/90 thresholds. Explicit period and denominator convention, supplied financing rates; Finance/Treasury decisions. |

## Verification requirements (not executed)
- Full consolidation before eliminations: parent revenue 1m, controlled subsidiaries 500k and 300k at 80% and 60% ownership: 1.8m, not 1.58m. Subsidiary profit 100k and 50k gives NCI 20k + 20k = 40k assuming proportional attribution and no adjustments.
- Missing subsidiary balances or market cap must remain missing; no synthetic actuals. Explicit simulation only.
- DSO 30, DIO 45, DPO 20 gives CCC 55 days; zero denominator typed undefined; no universal favourable label.
- Preserve all interfaces and tests; no migration or retirement until canonical API, numerical equivalence and consumer verification. Calculations does not own ledger integrity, accounting recognition or reporting.

## Status
Ratios Statements 16/16 retrieved; total 159/179 (88.8%); 14/16 packages retrieved. Tax 11 and Tax Reporting 9 remain. OVL-059, 065, 069, 071, 073, 116, 148, 210 remain open; 0/300 closed. No Rust tests run; no repository edits.
