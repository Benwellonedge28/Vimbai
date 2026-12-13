# Batch 106 — Financial mathematical interface closure

Design-only; pinned repository commit a8b5ac33941a5a008718c45c6771f0d78de503d3. Freshly retrieved original `rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md`, blob aaf25aab10e376d01c374a42d373fae98a836e86, opening 11000 characters. Its historical source findings refer to commit 7b5bbffc4e7bee61ebca07a0147e31514d971de9, not fresh consumer source inspection. Reported defects include missing rate default zero, unknown compounding annual, negative periods clamped, negative terminal cash flow omitted, negative IRR percentage inconsistency and NaN on failure. Preserve existing Money-based discounting improvements.

## Individual dispositions

| FC | Registered path | Proposed acceptance contract |
|---|---|---|
| FC-310 | `src/financial_math/cash_flows/present_value.rs` | Signed dated cash flows; explicit valuation date; missing rate fails. |
| FC-311 | `src/financial_math/curves/interpolation.rs` | Ordered unique knots; explicit interpolation/extrapolation; exact linear reference. |
| FC-312 | `src/financial_math/curves/mod.rs` | Exports curve contracts only; no market acquisition. |
| FC-313 | `src/financial_math/mod.rs` | Exports qualified financial mathematics; no reverse facade dependency. |
| FC-314 | `src/financial_math/rates/conventions.rs` | Typed nominal/effective conventions; explicit frequency and day count. |
| FC-315 | `src/financial_math/rates/mod.rs` | Exports rate conventions; no currency or market policy. |
| FC-316 | `src/financial_math/results/mod.rs` | Result includes assumptions, residual, precision and convergence status. |
| FC-317 | `src/financial_math/results/quantisation.rs` | Explicit quantum and rounding; preserve unrounded evidence. |
| FC-318 | `src/financial_math/schedules/amortisation.rs` | Principal conservation; signed payments; final residual explicit. |
| FC-319 | `src/financial_math/schedules/mod.rs` | Exports schedule semantics; no loan administration. |
| FC-320 | `src/financial_math/sensitivity/derivatives.rs` | Analytic or bounded numerical derivatives; generic differentiation ownership pending. |
| FC-321 | `src/financial_math/sensitivity/mod.rs` | Exports sensitivity contracts; no risk policy. |
| FC-322 | `src/financial_math/solvers/irr.rs` | Return candidate roots and search coverage; no arbitrary root selection. |
| FC-323 | `src/financial_math/solvers/mod.rs` | Exports solver contracts; generic solver ownership pending. |
| FC-324 | `src/financial_math/time_value/discounting.rs` | Signed cash flows; valid zero rate; reject invalid denominator. |
| FC-325 | `src/financial_math/time_value/mod.rs` | Exports time-value contracts; no valuation recognition. |

## Reference verification
Executed Python Fraction reference checks: 132 signed present/future value round trips (three principals, four rates, eleven periods), two roots of [-100,230,-132] at 10% and 20%, one negative IRR of -10% for [-100,90], one linear interpolation midpoint 0.8. Total 136 passed. These are reference identities, not Rust tests or a root-search algorithm test. Reproduce with exact rational powers and substitution in NPV.

## Admission and failure semantics
Financial Math owns compounding, discounting, amortisation and financial curve construction; Market Data owns observations, Calendar day counts, Statistics inference, Actuarial contingencies, Valuation measurement, Accounting recognition, Ledger Core commitment. Money remains authoritative magnitude. Missing rates are not zero; zero rate is valid; rate <= -1 for ordinary discrete discounting is outside domain; unsupported compounding fails. Solver results distinguish no root in searched interval, multiple roots, incomplete search and convergence failure. Do not claim global root completeness from a finite scan. Budget exhaustion returns typed incomplete result, not a posting-ready amount. Historical replay pins curve, policy, algorithm and evidence editions. No new dependency edges or status promotions; 187 incomplete prerequisite contracts remain the carried-forward baseline. Next Batch 107 statistical and actuarial interfaces.
