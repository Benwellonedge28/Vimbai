# Revision 77 — Budgeting internal reconciliation

Design-only comparison at pinned repository baseline ba0466dca2a0e33d60f482d6bab25210bc2128e7. Sources: budgeting/BUDGETING-CALCULATIONS-DESIGN.md existing and candidate inventories; reconciliation/BUDGETING-DOMAIN-BOUNDARY.md; Common Financial Mathematics, Statistics and Calendar comparisons; Finance, Treasury, Costing and Projects boundaries. No Common or domain redesign. Earlier candidate trees are inventories, not approved implementation.

## Existing files (9 paths: 8 Rust files including lib, and manifest)
| Path relative to budgeting/ | Disposition | Gate |
|---|---|---|
| Cargo.toml | Preserve | Dependency and consumer migration |
| src/lib.rs | Compatibility facade | Public API parity |
| src/budget.rs | Budgeting | Preserve budget model semantics |
| src/capex.rs | Finance / Financial Mathematics | NPV, IRR and cash-flow parity |
| src/cash.rs | Budgeting / Treasury | Opening/closing cash and timing parity |
| src/flexible.rs | Variance / Cost Accounting candidate | Compare flexible-budget equations and cost behaviour |
| src/forecasting.rs | Statistics | Forecast model, missing data and uncertainty parity |
| src/master.rs | Budgeting | Preserve component dependencies and avoid double counting |
| src/zero_based.rs | Budgeting | Preserve justification and decision semantics |

## Proposed inventory (19 paths)
| Path under budgeting/ | Disposition |
|---|---|
| src/models/mod.rs | Budgeting model registry |
| src/models/incremental.rs | Budgeting selects baseline; Financial Mathematics supplies growth |
| src/models/rolling.rs | Budgeting horizon; Calendar dates |
| src/models/driver_based.rs | Budgeting selects drivers; canonical arithmetic |
| src/models/activity_based.rs | Costing cost drivers; Budgeting plans |
| src/models/programme_based.rs | Budgeting programme policy |
| src/allocation/mod.rs | Common allocation; specialist Cost Accounting only if distinct |
| src/allocation/envelope.rs | Budgeting envelope authority |
| src/allocation/proportional.rs | Financial Mathematics exact allocation |
| src/forecasting/assumptions.rs | Budgeting versioned assumptions |
| src/forecasting/seasonal.rs | Statistics |
| src/forecasting/trend.rs | Statistics |
| src/forecasting/prediction_intervals.rs | Statistics |
| src/scenarios/mod.rs | Budgeting scenario definitions |
| src/scenarios/baseline.rs | Budgeting supplied scenario |
| src/scenarios/optimistic.rs | Budgeting supplied scenario; no hardcoded growth |
| src/scenarios/stress.rs | Budgeting / Risk supplied stress assumptions |
| tests/budget_models.rs | Preserve domain and numerical regression vectors |
| tests/forecast_accuracy.rs | Preserve statistical regression vectors |

## Numerical contracts and acceptance vectors
- Flexible budget F(q)=fixed+variable_rate*q; supplied fixed 1000, rate 5/unit, activity 120 gives 1600. Actual 1700 gives actual-minus-flexible variance 100; static at 100 units gives 1500, activity variance 100; total variance 200 = 100+100. No favourable/unfavourable policy in kernel. Mixed costs require explicit model and range; no extrapolation silently.
- Incremental 1000*(1+0.05)=1050; growth rate supplied, not a policy default. Negative baseline percentage requires explicit method; zero baseline percentage undefined.
- Cash roll-forward 500+300-200=600; projections separate from observed balances, not ledger authority. Currency and dates explicit; no duplicate receipts or internal transfers in supplied scope.
- Proportional allocation 100 at 3:2 gives 60/40; exact residual policy and stable identifiers supplied; zero total weight invalid unless explicit canonical contract permits zero allocation.
- CAPEX cash flow 110 in one year at 10% gives PV 100; initial outlay 90 gives NPV 10; delegate Financial Mathematics, no competing IRR solver.
- Forecast error actual 110 forecast 100 gives signed error 10 under actual-minus-forecast convention. Missing actual is unavailable, not zero. Prediction interval is not confidence interval for mean; delegate Statistics.
- Budget version, as-of, scope, currency, units, activity drivers, model version, scenario and rounding explicit. No hardcoded periods, limits or assumptions. No posting, budget enforcement, approval, scenario selection, data retrieval or scheduling.

## Internal conflicts and migration gates
Variance and Cost Accounting must compare normalized flexible-budget, price/volume/mix and overhead equations, cost scope, signs, precision and errors before choosing one owner. Existing interfaces stay until parity, consumers and feature preservation proven. Budgeting owns methodology, approval, revisions, envelopes and scenario interpretation. Generic forecasts and allocation delegate; missing canonical API blocks migration, never local fallback. No permanent independent Budgeting kernel certified. OVL-048,049,058,063,064,069,116,210 remain open. No Rust inspection or implementation verification performed in this revision.
