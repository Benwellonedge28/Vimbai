# Projects boundary — Revision 66
Source: rust/crates/domains/projects/PROJECTS-DESIGN.md at ba0466dca2a0e33d60f482d6bab25210bc2128e7. Full retrieval 122,392 characters; selected passages reviewed. Sections 56–59 assign earned value methodology to Projects, reusable arithmetic to existing authorities; job settlement delegates to vimbai_cost_accounting. PRJ-024 separates forecasts from actuals.

| Capability | Disposition | Acceptance test |
|---|---|---|
| Earned value | Existing performance_measures candidate after owner trace; Projects supplies PV, EV, AC, BAC and baseline | PV 100000, EV 80000, AC 90000: CV -10000, SV -20000; SV is money not duration |
| Performance indices | Generic ratio arithmetic delegated; no duplicate ratio engine | CPI 8/9, SPI 4/5; zero denominators undefined |
| Completion estimates | Specialised composition candidate; explicit forecast model | BAC 200000, CPI 8/9 yields EAC 225000; ETC 135000, VAC -25000; no rounding intermediate CPI |
| Job settlement | Preserve vimbai_cost_accounting settlement interface and Costing authority | Allocated 60+40 equals 100; no double count WIP or actual costs |
| Variance | Existing variance authority pending equivalence; Projects supplies baseline and sign semantics | Actual 110 vs budget 100 gives actual-minus-budget 10; no automatic favourable label |
| Scheduling | Calendar and Statistics; Projects owns graph and constraints | Reject cyclic precedence graph unless explicit supported model; no conversion of monetary SV into days |
| Profitability | Existing cost/ratio compositions; Costing and Accounting supply comparable facts | Revenue 120 cost 90 gives profit 30, margin 25%; zero revenue undefined |
| Appraisal and forecast | Common Financial Mathematics, Statistics, Valuation; Finance/Investment own decisions | 110 in one year at 10% discounts to 100 under annual convention; forecast never actual |

No new Projects package. No baseline administration, resource scheduling, project approval, posting or evidence retrieval. Preserve original/current approved baseline identifiers, as-of date, currency, cost scope, model assumptions and input versions at caller boundary. Exact Money; explicit precision for ratios; reject incompatible currencies and missing inputs; no silent zero. Negative values require explicit supported methodology. No duplicate fallback if canonical API unavailable. Preserve consumers and settle/JobSettlement until equivalence and migration proven. OVL-048, OVL-063, OVL-064, OVL-116, OVL-210 remain open. Common, Domains and Ledger Core unchanged.
