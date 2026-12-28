# Batch 90 — Financial Mathematics original closure review

Status: proposed design qualification; not implementation or D4 certification.

## Evidence
Repository Benwellonedge28/Vimbai, pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. Fresh retrieval of rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md, blob aaf25aab10e376d01c374a42d373fae98a836e86; opening 15,000 characters reviewed. Its embedded historical source findings refer to commit 7b5bbffc4e7bee61ebca07a0147e31514d971de9; not independently rechecked this batch.

## Ownership and migration
Financial Mathematics owns reusable interest, compounding, discounting, annuities, amortisation, financial curve construction and financial root-selection contracts. Money retains exact representation and arithmetic; Calendar owns day-count conventions; Statistics owns distributions; Actuarial owns life contingencies; Valuation owns measurement models; Accounting owns recognition; Ledger Core owns authoritative recording. Generic solver package allocation remains pending. No new dependency edges admitted. Preserve Finance Money-based discounting and existing convergence improvements through differential migration; do not migrate silent defaults from time_value.rs, irr.rs, discounting.rs, internal_rate_return.rs or net_present_value.rs. Split normal.rs distribution and pricing responsibilities through approved compatibility adapters, not duplicate algorithms.

## Numerical contract
Explicit rate units, compounding convention, signed cash flows, time basis, precision and rounding policy are mandatory. Exact rational or decimal results where representable; approximate operations return method version, error bound or declared tolerance, convergence evidence and input provenance. Never silently convert missing rates to zero, clamp negative periods, substitute zero for undefined ratios, or publish NaN. Root searches must distinguish no root, multiple roots, incomplete search and convergence; a bracketed solver cannot claim global uniqueness without proof. Curve interpolation and extrapolation require explicit policy and domain validation. Runtime supplies resource budget and cancellation; no partial authoritative result on exhaustion. Historical replay pins model, inputs, policies and numerical contract. Cross-platform approximate results require declared reproducibility criteria, not unsupported bitwise guarantees.

## Proposed acceptance vectors (not executed)
| ID | Input | Expected |
|---|---|---|
| FMQ-01 | 100 at 10% compounded annually twice | 121 |
| FMQ-02 | 100 discounted one period at zero rate | 100 |
| FMQ-03 | missing rate | unresolved, not zero |
| FMQ-04 | cash flows -100, 90 | IRR -10% |
| FMQ-05 | cash flows -100, 230, -132 | roots 10% and 20%; no silent selection |
| FMQ-06 | Gordon denominator r-g = 0 | typed undefined result |
| FMQ-07 | zero investment profitability index | undefined |
| FMQ-08 | terminal cash flow -20 at factor 0.8 | -16 |
| FMQ-09 | unknown compounding convention | reject |
| FMQ-10 | NaN or infinity | reject |
| FMQ-11 | linear interpolation between (1,0.9) and (3,0.7) at 2 | 0.8 under declared linear policy |
| FMQ-12 | solver budget exhausted | incomplete/nonconverged, no posting |

## Register continuity and admission
Existing OVL, CO, DA and FC registers remain unchanged. Bind these vectors to existing financial mathematics file contracts only after individual path and prerequisite verification. See specifications/financial_math/FINANCIAL-MODELS.md and SOLVER-AND-CURVE-CONTRACT.md. Full original clause comparison, fresh consumer audit, dependency approval and executable qualification remain pending. No source changes.
