# Revision 91 — Cross-package mathematical authority

Baseline: ba0466dca2a0e33d60f482d6bab25210bc2128e7. Evidence: all 16 internal reconciliation documents in this archive; previously reconciled Common and Domain designs. Target ownership is provisional; external owners are not modified.

| Capability | Overlap | Target authority | Contract / gate |
|---|---|---|---|
| Material, labour, overhead variance | cost_accounting; variance; budgeting | variance | Costing supplies standards; actual-minus-standard; preserve legacy wrappers |
| Sales price-volume-mix | variance; budgeting; performance_measures | variance | Explicit interaction convention; reconcile total |
| Equivalent units, ABC, job settlement | cost_accounting; reporting | cost_accounting | Preserve settle/JobSettlement; quantity and cost conservation |
| Margins, ratios, growth | performance_measures; ratios_statements; reporting | Common Financial Mathematics | Domain supplies definitions; zero denominator typed undefined |
| NPV, IRR, discounting, effective interest | capital_valuation; budgeting; ifrs; treasury_fx; advisory | Common Financial Mathematics | Multiple roots explicit; dated cash flows and zero rate |
| Option and derivative pricing | market_risk; treasury_fx; capital_valuation | Common Valuation | Model/version and inputs explicit |
| Forecasting, sampling, regression, quantiles | budgeting; assurance; advisory; market_risk; treasury_fx | Common Statistics | Preserve method, weighting and uncertainty |
| Financial VaR/ES composition | market_risk; treasury_fx | market_risk | Delegate quantiles; loss sign and tail convention explicit |
| Credit loss composition | market_risk; ifrs; group_accounting | market_risk candidate | Risk supplies PD/LGD/EAD; Valuation measurement; Accounting recognition |
| FX observations and conversion | treasury_fx; performance_measures; ifrs; group_accounting | Common Market Data / Financial Mathematics | No missing-rate unity; quote direction and snapshot |
| Liquidity ladder, funding gap, residual hedge | treasury_fx; market_risk | treasury_fx | Treasury supplies cash eligibility, maturity and scenario |
| Pension models | equity_payroll; group_accounting; ifrs | Common Actuarial | Accounting roll-forward policy; preserve both interfaces until parity |
| Partnership allocations and dilution | equity_payroll; group_accounting; capital_valuation | Common allocation / Ownership / Partnerships | Rights and entitlements supplied; no inferred control |
| Progressive bands, compound VAT | tax; tax_reporting | tax | Taxation supplies rules, order and rounding; no statutory defaults |
| Tax provisions, deferred tax, group tax | tax; tax_reporting; ifrs | Taxation / Accounting | Delegate tax arithmetic; no recognition in Calculations |
| Consolidation, goodwill, interim, segments | group_accounting; ratios_statements; ifrs; reporting | Accounting / Reporting | No independent balances or policy; delegate arithmetic |
| NRV, impairment, fair value | performance_measures; ifrs; group_accounting | Common Valuation / Accounting | Measurement vs recognition distinct |
| XBRL and report construction | reporting; tax_reporting; ratios_statements | Reporting | No serialization or taxonomy engine in Calculations |
| ESG factors and physical measures | reporting; performance_measures | Environmental / Common Units | Factor version and dimensions explicit |
| Audit-specific sampling and projection | assurance; advisory | Audit / Common Statistics | Specialised residual candidate only if no equivalent API |

## Structural decision
Retain five conditional packages: cost_accounting, variance, market_risk, treasury_fx, tax. Variance is independent of Cost Accounting because attribution spans sales, funding and budgets; Cost Accounting may delegate to Variance but Variance must not depend on Cost Accounting. Market Risk and Treasury FX remain separate: loss distribution versus liquidity/funding/hedge composition; both delegate pricing, FX and statistics. No cyclic dependencies. No new common-like utility crate. Other eleven packages remain compatibility/migration candidates; unresolved residuals (audit projection, EPS, cross-footing, insurance margin) must be tracked, not discarded.

## Migration contract
For each public symbol record old path, signature, consumers, target API, normalized equation, input units, currency, precision, rounding, errors, ordering, version and test evidence. Missing target API blocks migration; preserve legacy implementation without introducing a second one. Verify golden vectors and differential/property tests, then switch consumers and prove build/test parity before removal. No source deletion authorised. No I/O, accounting recognition, policy, workflow, persistence or ledger replay in retained kernels. Exact Money and checked arithmetic; approximate estimates explicitly typed. No arbitrary limits.

## Acceptance vectors
Variance: AQ=12 AP=5 SQ=10 SP=4 gives price 12 usage 8 total 20; both legacy and target must agree under same convention. Costing: 800 completed + 200 at 50% = 900 equivalent units. Risk: losses [0,10,20,30,40], nearest-rank 80% VaR=30, worst 20% mean=40. Treasury: 100+40-180=-40 gap; missing FX is error. Tax: 100 at 10% then 5% gives 115.50 versus additive 115. Pension roll-forward 1000+80+50+20-60=1090; compare both legacy modules. These are design vectors, not executed Rust tests.

## Open work
Detailed symbol mapping, canonical API availability, final file tree, all 300 findings semantic review, and source parity remain pending. No findings closed.
