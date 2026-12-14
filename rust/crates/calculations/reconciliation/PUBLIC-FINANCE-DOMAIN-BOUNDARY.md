# Public Finance boundary — Revision 67
Source: rust/crates/domains/public_finance/PUBLIC-FINANCE-DESIGN.md at ba0466dca2a0e33d60f482d6bab25210bc2128e7. Full retrieval 149,498 characters; selected passages reviewed. Historical defects: caller-supplied fiscal ratios and missing ratios defaulting to zero. Parts VIII, IX and XXIII delegate reusable mathematics and budget calculations.

| Capability | Disposition | Acceptance test |
|---|---|---|
| Fiscal ratios | Existing ratios_statements candidate; generic division delegated | Debt 60bn / GDP 100bn = 60%; absent GDP unavailable; zero denominator undefined; align currency, scope and time |
| Budget execution | Budgeting owns methodology; existing variance arithmetic | Actual 80m / authorised budget 100m = 80%; not legal spending authority |
| Fiscal balance | Pure composition candidate; Accounting supplies recognised facts and basis | Revenue 90m less expenditure 100m = -10m; distinguish cash and accrual |
| Debt service | Common Financial Mathematics and Calendar; Treasury owns debt operations | Principal 1000, annual interest 5%, one year simple interest 50; no assumed convention |
| Transfers | Common exact allocation; Public Finance supplies formula parameters | 100 allocated by 3:2 weights yields 60 and 40; zero total weights rejected |
| Fiscal scenarios | Statistics and Financial Mathematics; no duplicated forecast engine | Missing observation not zero; retain scenario and vintage; forecast not actual |
| Public appraisal | Common Financial Mathematics and Valuation; Finance owns methodology | 110 discounted one year at 10% = 100; explicit social discount rate, no default |
| Intergenerational projections | Common Actuarial and Statistics | Preserve cohort assumptions and uncertainty; no independent actuarial model |

No new Public Finance calculations package. No appropriations, fiscal authorisation, debt registry, tax determination, compliance verdict or posting. No universal debt ceiling or deficit threshold. Exact Money, explicit ratio precision, denominator validation, comparable institutional perimeter, as-of dates, data vintages and accounting basis. Consolidation eliminations supplied by Accounting, never inferred from totals. Preserve existing consumers until canonical API and equivalence verified; no duplicate fallback. OVL-048, OVL-073, OVL-116, OVL-210 remain open. Common, Domains and Ledger Core unchanged.
