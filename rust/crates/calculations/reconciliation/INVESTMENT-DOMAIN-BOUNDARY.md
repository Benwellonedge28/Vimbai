# Investment domain boundary — Revision 37

Source: `rust/crates/domains/investment/INVESTMENT-DESIGN.md`, pinned commit `ba0466dca2a0e33d60f482d6bab25210bc2128e7`. All continuation pages retrieved (92,524 characters); comparison uses extracted ownership passages, not Rust source inspection.

## Controlling decisions
Investment owns portfolios, positions, mandates, strategies, lifecycle and recommendations. Calculations accepts explicit immutable numerical inputs and returns results, not decisions. Common remains frozen. The source states: “General mathematical corrections belong in the appropriate shared calculation foundations, not duplicated inside Investment.”

| Existing module (identified in domain design) | Proposed disposition | Acceptance gate |
|---|---|---|
| advisory/src/portfolios.rs | Retain unique portfolio composition only; delegate generic optimisation | Distinguish market-value, notional and risk weights; no fixed earnings-at-risk assumption |
| capital_valuation/src/allocation.rs | Delegate generic allocation; retain unique composition | Conservation, residual and infeasible constraints |
| capital_valuation/src/appraisal.rs | Retain unique numerical appraisal; lifecycle stays Investment | Explicit assumptions and zero-rate cases |
| capital_valuation/src/capital_budgeting.rs | Delegate NPV/IRR; retain unique composition | Compare canonical outputs and constraints |
| capital_valuation/src/capital_returns.rs | Delegate generic return mathematics | Cash-flow timing, zero denominator, negative baseline |
| capital_valuation/src/dcf.rs | Delegate Financial Mathematics or Valuation according to semantics | Irregular dates, zero rates, currency consistency |
| capital_valuation/src/irr.rs | Delegate Financial Mathematics | Multiple/no roots, nonconvergence and uncertainty |
| capital_valuation/src/payback.rs | Delegate Financial Mathematics | No recovery, partial periods, discounted versus undiscounted |
| capital_valuation/src/risk_return.rs | Delegate statistics and generic returns; retain unique composition | Explicit risk-free rate, horizon, covariance and units |
| capital_valuation/src/valuation.rs | Delegate Common Valuation | Model version and missing inputs |
| market_risk/src/var.rs | Retain specialised risk composition only | Confidence, horizon, tail convention and uncertainty |
| market_risk/src/credit.rs | Retain unique credit mathematics | Probability bounds and exposure consistency |
| market_risk/src/options.rs | Delegate option pricing to Valuation | Canonical model parity and invalid inputs |
| treasury_fx/src/derivatives.rs | Delegate pricing; retain unique numerical composition | No duplicated model; instrument terms supplied |
| treasury_fx/src/hedging_analytics.rs | Retain unique hedge mathematics | No hedge eligibility decision; explicit methodology |

The source inventory contains fourteen table entries plus the portfolio module discussed in the findings; the matrix covers fifteen distinct paths. No deletion or migration is authorised. Missing canonical APIs block migration rather than justify competing implementations. Six-decimal wire precision is not an internal precision ceiling. Preserve compatibility, historical results and all 300 findings. OVL-048,049,050,051,058,116,210 remain open pending equivalence and consumer verification.
