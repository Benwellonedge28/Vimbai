# Revision 137: Cross-package authority
Evidence: source reconciliation revisions 116–136, pinned source 77fab4aae4704665ce848f2b9cacdaf500b8b285. Synthesis, not new source retrieval.

| Capability | Existing packages | Proposed authority | Verification gate |
|---|---|---|---|
| Options | Market Risk, Treasury FX, IFRS | Common Valuation/Statistics | parity, expiry, Greek units, exotic models |
| FX conversion | Treasury FX, Performance Measures, IFRS | Common Financial Math/Market Data | quote direction, missing rate error |
| Hedge residual | Treasury FX, Performance Measures | Treasury FX | signed exposure, currency, maturity |
| Labour variance | Cost Accounting, Variance | Variance | conservation, idle time |
| Ratios | Ratios Statements, Reporting, Performance Measures | Common Financial Math | undefined denominator, dimensions |
| Pensions | Equity Payroll, Group Accounting | Common Actuarial | roll-forward, missing versus zero |
| Consolidation | Group Accounting, Ratios Statements | Accounting | full consolidation, individual NCI |
| R&D credits | Tax, Tax Reporting | single specialist interface pending verification | supplied rates and qualifying costs |
| Tax provisions | Tax, Tax Reporting | Accounting/Taxation | signed differences and rates |
| Tax risk | Tax, Tax Reporting | Risk/Taxation | supplied currency-aware thresholds |
| XBRL | Reporting, Tax Reporting | Reporting | facts, contexts, units |
| Inventory costing | Performance Measures, Cost Accounting | specialist costing pending equivalence | FIFO, weighted average, conservation |
| Forecasting | Budgeting, Treasury FX | Common Statistics | explicit model, horizon, uncertainty |
| Target costing | Cost Accounting duplicate modules | Cost Accounting pending uniqueness | exact cost bridge |
| EPS | Equity Payroll, Ratios Statements | single interface pending verification | weighted shares, dilution |

For every capability identify public symbols and consumers, verify canonical API existence and semantics, preserve wrappers, test independent fixtures and properties, distinguish intentional defect corrections from regressions, migrate with rollback, retire only with approval. Missing canonical APIs block migration. Five provisional retained packages and eleven protected transitional packages. No dependency on Ledger Core, Domains, Platform, Runtime, storage or network. No Common redesign. All 300 findings open; no Rust tests executed. Next: canonical API and consumer verification.
