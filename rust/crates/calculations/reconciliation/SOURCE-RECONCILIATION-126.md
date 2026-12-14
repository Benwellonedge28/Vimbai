# Source reconciliation 126

Pinned source commit: 77fab4aae4704665ce848f2b9cacdaf500b8b285. Persistent context 26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f. Eight files retrieved through EOF using automatic pagination; selected implementation lines inspected, not exhaustive review. No tests executed or findings closed.

## Group Accounting
- consolidation.rs (cca1fc8106b0b4c21c4784b2cc164b4a22e619aa): ownership-weighted revenue and profit, average NCI percentage. For controlled subsidiaries under full consolidation use full balances before eliminations and individual NCI attribution. Parent revenue 1000, subsidiaries 500 and 300, ownership 80% and 60%: full revenue 1800 before eliminations, not 1580. Subsidiary profits 100 and 50: NCI 20+20=40. Accounting determines scope and adjustments.
- consolidation_views.rs (f696cedf383719864340706fa593e6d91e710d11): fixed consideration base 6000000 and NCI base 1500000, FX fallback 1.0, positive goodwill floor. Require actual evidence, signed residual and explicit recognition outside Calculations. Market Data and Financial Math canonical FX; missing rate typed error.
- lib.rs (a191d4d5b67af3422eff550358d8f05eac8ceb0c) and tests.rs (75b7c8ee406bcf48ea5990696075a17716002a5b): retrieved, detailed interface and test review pending. Preserve both.

## IFRS
- interim.rs (19f9ff01d831183a91bb2d4ec722dc3612316101): fixed period revenue, tax 25%, liabilities 60% of assets, assets eight times revenue, YTD profit 12% of revenue. No fabricated actuals; explicit simulation inputs only. Accounting and Reporting own statements; Taxation supplies applicable inputs.

## Reporting
- management.rs (d1952773366df64ec3d8c4b1dbb72723612aa1c7): fallback numeric inputs, local ratios and variance status. Delegate generic ratios and variance; preserve missingness and explicit sign convention.
- project_accounting.rs (c126d35a853bb4a07cc2946f08604aa88eb289e7): fixed labour rate 75, missing numbers zero. Supplied rate 12 times 100 hours = 1200, not 7500. Projects and Costing supply evidence, Accounting owns recognition.
- regulatory.rs (a2a520ad78a7f7a1220e0000ee7b48300a5a2fff): missing numeric fields default zero. Regulatory and Reporting own requirements; no invented observations.

## Gates
Preserve existing interfaces and features pending canonical API, independent numerical tests and consumer migration. OVL-059,065,066,069,071,073,116,148,210 remain open. Group Accounting 11/11, IFRS 4/9, Reporting 8/10; overall 101/179 retrieved. 0/300 closed. No changes outside Calculations design archive. Next: IFRS instruments, lease_accounting, revenue, share_based, lib; Reporting analysis and lib.
