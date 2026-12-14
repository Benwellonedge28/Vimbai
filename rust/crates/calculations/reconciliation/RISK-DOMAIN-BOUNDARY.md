# Risk domain boundary — Revision 30

Evidence: `rust/crates/domains/risk/RISK-DESIGN.md`, pinned commit `ba0466dca2a0e33d60f482d6bab25210bc2128e7`. Continuation retrieval completed (105276 characters returned); relevant passages extracted, not exhaustive algorithm equivalence verification.

The design assigns “Stateless specialised calculations” to calculation crates and states that Statistics and specialised calculation crates own reusable mathematical implementations. Section 14.1 discusses VaR and expected shortfall. The existing-module matrix explicitly identifies credit, distress, options, regulatory, var, risk_return and treasury_fx. These are design statements, not fresh source audits.

| Existing capability | Target disposition | Verification gate |
|---|---|---|
| market_risk/var | Candidate specialised loss quantile and tail-loss composition; delegate distribution and estimation primitives to Statistics | Explicit loss sign, horizon, confidence, quantile convention, fractional tail mass, ties, weights, missing observations; ES >= VaR under consistent upper-loss-tail convention |
| market_risk/credit | Preserve specialised parameter-driven expected-loss composition; Risk supplies approved exposure, PD and LGD; Valuation and Financial Mathematics supply applicable measurement and discounting | Probability bounds, currency consistency, scenario weights, exposure timing, no duplicate IFRS ECL engine; Accounting selects recognition |
| market_risk/distress | Versioned numerical score only; Risk interprets score | Model version, units, applicability, coefficient provenance, missing input rejection |
| market_risk/options | Delegate pricing to Common Valuation after parity; retain no competing pricing engine | Model and convention parity, Greeks, expiry and boundary cases |
| market_risk/regulatory | Candidate pure formulas with explicit methodology profile; Regulatory selects applicable rule and Risk manages limits | Effective profile, units, rounding, unsupported rule rejection; no hardcoded jurisdiction defaults |
| capital_valuation/risk_return | Delegate generic returns and statistical methods; retain only unique composition | Zero volatility, missing observations, aligned horizons, explicit benchmark and risk-free rate |
| treasury_fx | Preserve unique exposure mathematics; delegate FX observations, conversion and valuation | Snapshot provenance, currency pairs, no missing-rate fallback, hedge sign and unit consistency |

## Numerical contract
Exact observed Money inputs must remain distinguishable from uncertain estimates. Reject non-finite outputs, invalid probabilities and incompatible units; explicitly report indeterminate results. Supply all observations, scenarios, model versions, horizons, seeds where applicable, precision and rounding as inputs. No clock, database, network, mutable risk register or policy decisions. No hidden confidence defaults. Risk owns backtesting governance, scenario selection, risk appetite, monitoring and mitigation; pure numerical backtest metrics may delegate to Statistics. Preserve all existing capabilities and interfaces until parity, migration and consumer tests pass. OVL-050,051,065,066,077,116,150,151,210 remain open; no closure or deletion authorised.
