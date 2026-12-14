# Budgeting domain boundary — revision 32

Evidence: rust/crates/domains/budgeting/BUDGETING-DESIGN.md at ba0466dca2a0e33d60f482d6bab25210bc2128e7. Complete continuation retrieval (111831 characters); extracted ownership passages reviewed, not source code or exhaustive equivalence. Common and Domains frozen.

| Design evidence | Calculations disposition | Acceptance gate |
|---|---|---|
| Section 39: absolute and percentage variance; zero denominator explicitly undefined | Reuse one shared difference/ratio implementation; no competing primitive | Zero, negative and positive baselines; exact Money subtraction; explicit denominator convention |
| Section 39: price, volume, quantity, efficiency, rate, mix, yield, capacity, timing, FX and structural variance | Inventory specialised decompositions in variance and cost_accounting; retain only distinct compositions | Sum of components equals total under declared attribution order; rounding residual explicit; same currency or explicit conversion |
| Section 39: favourable/unfavourable, materiality, policy, evidence | Domain owns interpretation and thresholds; pure formula accepts explicit numeric inputs | No hardcoded 5%/10%; no implicit revenue/expense sign policy |
| Flexible budget variance | Candidate specialised composition; domain selects activity basis and assumptions | Fixed/variable inputs, zero activity, incompatible units, exact reconciliation |
| Capital budgeting consumes shared NPV, IRR, payback and DCF | Delegate to Common Financial Mathematics and Valuation as applicable | Zero rate, irregular dates, multiple/no IRR, explicit cash flow conventions |
| Common Statistics owns regression, time series, probability, estimation and simulation | No duplicate forecasting or simulation engine | Missing observations explicit; reproducible seed supplied; uncertainty reported |
| Missing actuals represented as 95% of budget in historical design finding | Never fabricate actuals; reject missing input or return explicit incomplete result | Missing versus zero distinguished |
| Historical incorrect calculations identifiable | Preserve versioned legacy outputs and compatibility until approved migration | Golden fixtures, consumer parity, no silent restatement |

## Conflict and migration gate
Budgeting proposes files under src/variance/ and owns budget variance as a business capability. This is not permission to duplicate pure formulas. Analytics explicitly preserves existing variance mathematics pending approved consolidation; Costing delegates specialised costing mathematics. Resolve formula identity across all three designs before selecting a canonical implementation. No changes to domain designs, no deletions, no finding closure. OVL-048,049,063,064,116,210 remain open. Scenario selection, approvals, persistence, alerts and budget controls are excluded from Calculations. No new dependency from Calculations to Domains.
