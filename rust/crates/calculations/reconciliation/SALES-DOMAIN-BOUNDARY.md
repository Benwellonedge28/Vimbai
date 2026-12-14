# Sales boundary — Revision 70
Source: rust/crates/domains/sales/SALES-DESIGN.md at ba0466dca2a0e33d60f482d6bab25210bc2128e7. Full retrieval 115,851 characters; selected passages reviewed. Sales explicitly delegates discounts to Invoicing and costs/margins to Costing; Catalogue owns offering prices. Fixed result limits must not truncate authoritative aggregates.

| Capability | Disposition | Acceptance test |
|---|---|---|
| Discount arithmetic | Common Financial Mathematics; Invoicing supplies ordered applicable rules | 100 x .9 x .8 = 72; not 70; preserve explicit rounding stages |
| Margin and markup | Existing performance_measures/ratios_statements candidates; Costing supplies basis | Revenue 100 cost 60: profit 40, margin 40%, markup 2/3; zero denominator undefined |
| Commission | Common allocation and rate arithmetic; Sales/Contracts supply entitlement; Payroll/Payables own consequences | 1000 x .05 = 50; no assumed eligibility or rate |
| Sales variance | Existing variance candidate; align quantities, currency and baseline | 100 x (12-10)=200 actual-minus-standard; mix/volume decomposition must reconcile total |
| Returns | Sales supplies original transaction; Costing supplies cost; Accounting supplies recognition | Two units at original net price 9 = 18; do not substitute current price or infer refund approval |
| Tax-inclusive pricing | Taxation supplies basis and rate; generic arithmetic delegated | 115 at supplied single 15% rate = 100 + 15; no assumed tax treatment |
| Revenue allocation | Common exact allocation; Accounting supplies recognition and allocation basis | 100 split 3:2 = 60+40; no recognition decision |
| Forecast and profitability | Statistics owns generic forecasts; Costing/Analytics supply methodology | Missing observations not zero; forecasts distinct from actuals; no truncated totals |

No new Sales calculations package. Preserve accepted historical price, discount sequence, currency, cost basis and rounding evidence. Exact Money; no binary float authoritative monetary outputs. No sales lifecycle, eligibility, commission administration, posting or recognition. Verify canonical API availability, consumer migration and equivalence before removing any implementation. OVL-063, OVL-073, OVL-116, OVL-153, OVL-210 remain open. Common, Domains and Ledger Core unchanged.
