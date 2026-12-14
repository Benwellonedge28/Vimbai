# Revision 83 — Market Risk internal reconciliation

Evidence: Revision 82 market_risk design inventory; R30 Risk domain boundary; Common Statistics, Valuation, Actuarial and Financial Mathematics comparisons. Conditional retention only, not source migration approval.

## Existing paths

| Path | Disposition |
|---|---|
| `Cargo.toml` | Compatibility manifest |
| `src/lib.rs` | Pure interface |
| `src/credit.rs` | Specialist loss composition candidate; Risk supplies exposures |
| `src/distress.rs` | Specialist score candidate; Risk supplies coefficients and interpretation |
| `src/fraud.rs` | Risk/Audit/Intelligence; Statistics algorithms |
| `src/operational.rs` | Risk; Statistics distributions |
| `src/options.rs` | Common Valuation |
| `src/regulatory.rs` | Parameterised arithmetic only; Regulatory rules |
| `src/var.rs` | Specialist loss composition candidate; Statistics quantiles |
| `src/tests.rs` | Preserve regression tests |

## Proposed paths

| Path | Disposition |
|---|---|
| `market/mod.rs` | Conditional specialist interface |
| `market/historical_var.rs` | Loss composition; Statistics quantile |
| `market/parametric_var.rs` | Loss composition; Statistics distribution |
| `market/expected_shortfall.rs` | Tail loss composition; Statistics tail estimator |
| `market/factor_exposure.rs` | Risk/Statistics |
| `credit/probability_of_default.rs` | Risk/Statistics |
| `credit/loss_given_default.rs` | Risk/Valuation |
| `credit/exposure_at_default.rs` | Risk/Financial Instruments |
| `credit/migration_matrix.rs` | Risk/Statistics |
| `stress_testing/mod.rs` | Risk |
| `stress_testing/historical.rs` | Risk/Market Data |
| `stress_testing/hypothetical.rs` | Risk/Valuation |
| `stress_testing/reverse_stress.rs` | Risk/Statistics |
| `concentration/mod.rs` | Risk |
| `concentration/counterparty.rs` | Risk; delegate aggregation |
| `concentration/sector.rs` | Risk/Classification |
| `validation/mod.rs` | Risk |
| `validation/backtesting.rs` | Risk/Statistics |
| `validation/calibration.rs` | Statistics/Valuation |
| `tests/risk_vectors.rs` | Preserve |
| `tests/stress_scenarios.rs` | Preserve |
| `tests/statistical_accuracy.rs` | Preserve |

## Numerical contracts and acceptance vectors
- Historical losses [0,10,20,30,40], supplied nearest-rank 80% quantile: VaR 30. Worst 20% mean: ES 40. Specify loss sign, confidence, horizon, quantile and fractional-tail convention; delegate generic estimators. Empty sample is undefined, not zero.
- EAD 100000, PD .05, LGD .4: simplified undiscounted loss 2000. Reject probabilities outside [0,1]; do not infer IFRS staging, scenario weights or regulatory eligibility. IFRS and credit risk must share equivalent arithmetic, not competing models.
- Supplied risk-weighted exposures 100 at .5 and 200 at 1: total 250; supplied capital 25 gives ratio 10%. No compliance assertion; zero denominator undefined.
- Concentration 60/100 = .6; require aligned exposure basis and currency. Missing exposure is not zero. Distress score coefficients and version supplied, never infer insolvency.
- Scenario losses 10 and 30 weighted .25 and .75 yield 25; weights must sum to one or explicit normalisation policy supplied. No hidden independence assumption.
- Options pricing delegates to Valuation; no local Black-Scholes or normal CDF fallback. Actuarial loss models delegate to Actuarial. Treasury FX exposure composition and capital valuation risk-return must compare semantic contracts before consolidation.

## Migration gates
Inventory all consumers and public signatures; compare equations, loss conventions, units, horizon, precision, errors and model versions. Preserve existing outputs and regression fixtures until parity or documented correction approved. Exact Money for authoritative monetary values; approximate statistical estimates explicitly tagged with precision and provenance. No policy selection, market fetch, state, posting, or random seed implicit in kernel. Missing canonical APIs block migration. No source deletion or Common changes authorised.

Open findings: OVL-050, OVL-051, OVL-058, OVL-069, OVL-077, OVL-116, OVL-150, OVL-151, OVL-210. No finding closed. Design vectors not executed Rust tests.
