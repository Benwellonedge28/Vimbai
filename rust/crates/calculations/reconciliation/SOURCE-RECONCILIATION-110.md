# Source reconciliation 110 — Advisory (partial reads)

Pinned commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Context: `26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f`.

All seven files returned initial chunks only. Continue each at returned offset 2286. No full file review, compilation, consumer verification or finding closure is claimed.

| File | Blob SHA | Total characters | Observed behaviour | Proposed correction / acceptance gate |
|---|---|---:|---|---|
| audit.rs | 8364e0472195716af85d98aa84aa1b0e763818f7 | 17457 | f64 transfer pricing, absolute adjustment totals | Taxation owns compliance; preserve signed adjustment and absolute aggregate separately; validate range; 120 against 80–100 gives -20 signed and 20 absolute |
| contracts.rs | 7cdf42262de177c0a56c18522090342516c9bec8 | 2728 | missing estimated cost falls back to incurred; profit floored | Accounting owns recognition; missing estimate errors; 40/100 gives 40% progress; no inferred recognition |
| lib.rs | 6192ece76391ebc782a0b61367f5e98a0a8517bd | 16727 | num and money_of default invalid values to zero; div zero returns zero; forbid unsafe | preserve legacy adapter until consumers migrate; typed missing/invalid/undefined; exact 9007199254740993 + 1 |
| portfolios.rs | e6e592f532f631a68beda82e4fb7b395f3fa4a36 | 15539 | fixed tracking error .02 and alpha uses .05; documented fixed return and buckets | Investment/Risk own assumptions; Statistics/Financial Math canonical; missing observations error; weights conserve total; verify documented behaviours against remaining body |
| studies.rs | 5821f72150445daa70784d4ab2c2343f8e651837 | 26520 | local f64 discounting, missing flow becomes zero; documented thresholds | Financial Math discounting; Finance/Accounting own decisions; 110/1.1=100; missing flow error |
| substantive_testing.rs | c25c34127e4550a9077d933a87e03837e16689cf | 5524 | exact Money absolute accumulation, sample prefix and count projection | preserve exact arithmetic; Audit owns sampling/conclusion; validate actual sample size and method; count projection 10/4=2.5 only under explicit method |
| treasury.rs | 4327f792573bbe241e407941d6f99882761a58d9 | 10137 | f64 cash sums, threshold on aggregate; documented fixed covenants and self-comparison | Treasury/Contracts own policies; exact currency-compatible sums; supplied thresholds; verify remaining bodies |

These are proposed design corrections, not implemented changes. No canonical API availability is assumed. No source files changed. Next: continue all seven reads, inventory public symbols and consumers, verify canonical equivalents before migration.
