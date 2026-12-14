# Revision 120 — Capital Valuation source reconciliation
Pinned source commit: 77fab4aae4704665ce848f2b9cacdaf500b8b285. All 16 Rust files retrieved to EOF through Repository Manager batch continuation. Review of selected source lines, not exhaustive semantic or test verification.

| Source | Evidence / required action |
|---|---|
| acquisition_financing.rs | Missing numeric inputs become zero; supplied financing terms and checked ratios required. |
| allocation.rs | Equal-weight target is not proof of optimisation; discrete IRR probes and fixed scoring weights require canonical solvers and caller policy. |
| appraisal.rs | IRR step 0.01; distinguish unrecovered payback from zero and validate discount rate. |
| capital_budgeting.rs | Zero investment yields zero PI; inspect IRR formula before migration. |
| capital_returns.rs | WACC, rates, annuities, discount factors and payback delegate to Common Financial Math; checked period conversion. |
| corporate_events.rs | Failed f64 to Money conversion becomes zero; exact inputs and typed errors; Equity/Ownership/Accounting policy outside calculations. |
| dcf.rs | Residual included only if positive; signed terminal flows required. |
| growth.rs | Zero denominator becomes zero; undefined ratio required. |
| irr.rs | Fixed upper bound 10 and positive-only residual; explicit convergence, brackets, multiple roots and signed flows. |
| lib.rs | Adapters default discount rate to 0.10 and malformed values to zero; preserve compatibility only until verified migration. |
| merger.rs | One-year and two-year IRR labels use ratio times 100 and 50; require dated cash-flow solver. |
| payback.rs | Review unrecovered and fractional periods against canonical method. |
| queued.rs | Retrieved; detailed runtime boundary review pending. |
| risk_return.rs | Fixed fallback 0.02 and undefined ratios; verify assumptions and delegate statistics. |
| time_value.rs | Unknown compounding falls back to annual; checked period arithmetic and typed method validation. |
| valuation.rs | Fixed dividend growth 0.05, fallback comparable multiple 10; supplied model assumptions and canonical Valuation. |

## Acceptance criteria (proposed, not executed)
- Initial outlay 100, one-year receipt 110: IRR 10%, NPV at 10% zero.
- Initial outlay 100, year-one receipt 110 and residual liability -11: NPV at 10% = -10.
- Unknown compounding method: typed error. Zero investment: undefined PI. Missing rate: explicit missing input.
- Equal weighting is a baseline, not an optimality certificate. No hardcoded risk or valuation assumptions.
- Preserve all existing interfaces until canonical API, numerical equivalence, and consumer migration are verified. Common Financial Math owns generic TVM, rates, returns and discounting; Common Valuation owns model semantics; Statistics owns optimisation and statistical methods; Finance/Investment/Risk/Equity/Ownership/Accounting own decisions. Runtime owns queued execution. No Common, Domain or Ledger Core edits.

Progress: 36/179 Rust files retrieved to EOF; 0/300 findings closed. OVL-048,049,050,058,069,116,148,149,151,210 remain open. Next: targeted Capital Valuation source and test review. No Rust implementation or tests performed.
