# Capital Valuation internal reconciliation — Revision 78
Baseline: ba0466dca2a0e33d60f482d6bab25210bc2128e7; source is the archived package design and prior Common/domain design comparisons, not Rust implementation inspection.
Decision: conditional migration candidate; no permanent residual approved. Common remains frozen. All destinations below are design-level responsibilities, not verified APIs or instructions to edit other crates.

## Path-level disposition
| Path | Proposed authority |
|---|---|
| `capital_valuation/Cargo.toml` | Preserve manifest |
| `capital_valuation/src/lib.rs` | Compatibility facade |
| `capital_valuation/src/acquisition_financing.rs` | Finance / Financial Mathematics |
| `capital_valuation/src/allocation.rs` | Financial Mathematics / Statistics |
| `capital_valuation/src/appraisal.rs` | Finance / Valuation |
| `capital_valuation/src/capital_budgeting.rs` | Financial Mathematics |
| `capital_valuation/src/capital_returns.rs` | Financial Mathematics |
| `capital_valuation/src/corporate_events.rs` | Equity / Ownership |
| `capital_valuation/src/dcf.rs` | Valuation / Financial Mathematics |
| `capital_valuation/src/growth.rs` | Financial Mathematics |
| `capital_valuation/src/irr.rs` | Financial Mathematics |
| `capital_valuation/src/merger.rs` | Valuation / Equity / Accounting |
| `capital_valuation/src/payback.rs` | Financial Mathematics |
| `capital_valuation/src/queued.rs` | Runtime |
| `capital_valuation/src/risk_return.rs` | Risk / Financial Mathematics / Statistics |
| `capital_valuation/src/time_value.rs` | Financial Mathematics |
| `capital_valuation/src/valuation.rs` | Valuation |
| `capital_valuation/src/enterprise/mod.rs` | Valuation |
| `capital_valuation/src/enterprise/free_cash_flow.rs` | Valuation / Finance |
| `capital_valuation/src/enterprise/terminal_value.rs` | Valuation |
| `capital_valuation/src/enterprise/adjusted_present_value.rs` | Valuation |
| `capital_valuation/src/enterprise/comparable_companies.rs` | Valuation |
| `capital_valuation/src/securities/mod.rs` | Valuation |
| `capital_valuation/src/securities/equity.rs` | Valuation |
| `capital_valuation/src/securities/bonds.rs` | Valuation / Financial Mathematics |
| `capital_valuation/src/securities/preferred_shares.rs` | Valuation |
| `capital_valuation/src/securities/convertible_instruments.rs` | Valuation / Financial Instruments |
| `capital_valuation/src/investment_appraisal/mod.rs` | Finance / Financial Mathematics |
| `capital_valuation/src/investment_appraisal/profitability_index.rs` | Financial Mathematics |
| `capital_valuation/src/investment_appraisal/modified_irr.rs` | Financial Mathematics |
| `capital_valuation/src/investment_appraisal/equivalent_annual_cost.rs` | Financial Mathematics |
| `capital_valuation/src/investment_appraisal/capital_rationing.rs` | Finance / Statistics |
| `capital_valuation/src/uncertainty/mod.rs` | Valuation / Statistics |
| `capital_valuation/src/uncertainty/sensitivity.rs` | Valuation |
| `capital_valuation/src/uncertainty/scenario_valuation.rs` | Valuation |
| `capital_valuation/tests/valuation_vectors.rs` | Preserve valuation vectors |
| `capital_valuation/tests/multiple_irr_roots.rs` | Preserve solver vectors |
| `capital_valuation/tests/precision.rs` | Preserve precision vectors |

## Numerical contracts and reference vectors
| Case | Inputs | Expected |
|---|---|---|
| DCF | 110 in one year, 10% | 100 |
| NPV | -90 now, 110 in one year, 10% | 10 |
| Zero-rate NPV | -90 now, 110 later | 20 |
| Multiple IRR roots | -100, 230, -132 at annual intervals | 10% and 20%; no silent root selection |
| No IRR | 100, 110 | Explicit no admissible root |
| Perpetuity terminal value | next cash flow 10, discount 10%, growth 2% | 125 |
| Invalid perpetuity | discount equals growth | Typed invalid model input |
| Profitability index | PV inflows 100, initial outlay 80 | 1.25 |
| Holding-period return | initial 100, final 110, distribution 5 | 15% |
| Simple payback | outlay 100, annual inflow 40, uniform intra-year assumption | 2.5 years |
| Equal-rights dilution | 100 old shares, 25 new | old fraction 80%; not control determination |

Cash-flow signs, dates, compounding, rate basis, currency, valuation date, method, assumptions and market snapshot must be explicit. Irregular dates use Calendar. Solver results distinguish no root, multiple roots, nonconvergence and invalid input. Approximate roots carry residual and tolerance; no authoritative Money via binary float. Terminal growth assumptions and cash-flow selection belong to Valuation. Risk supplies risk assumptions; Finance/Investment own decisions; Accounting owns recognition and goodwill. No fixed earnings-at-risk percentage, automatic merger approval or queued execution inside pure functions.

## Internal duplication and migration gates
Advisory studies and portfolios, Budgeting capex, Market Risk options and risk-return, Treasury FX financing and Group Accounting merger/goodwill must delegate the same canonical algorithms, not copy them. Preserve all public interfaces until consumer inventory, API availability, numerical parity (including edge cases), feature coverage and migration tests are demonstrated. Missing Common API is a blocker, not permission for a fallback. Do not change Common, Domains or Ledger Core. OVL-048,049,050,058,059,069,116,148,149,151,210 remain open. No source migration or deletion authorised.
