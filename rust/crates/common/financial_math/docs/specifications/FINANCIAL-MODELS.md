# Financial mathematical models

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

## Model contract
Every calculation binds currency, cash-flow timing, calendar edition, rate convention, precision context and algorithm edition. Use exact decimal or rational intermediates; nonterminating results require certified bounds. Never substitute zero for absent rates. No posting or accounting recognition.

## Time value and curves
For periodic effective rate r and integer n, discount factor is (1+r)^(-n), with 1+r positive. Fractional powers require bounded approximation. Simple interest uses 1/(1+r*t) only in its admissible domain. Present value is sum of cash flows times factors, with one currency or explicit conversion evidence. Curve knots must be ordered and unique; interpolation and extrapolation are explicit conventions. Exact knots reproduce their stored values.

## Schedules and solvers
Amortisation separates principal, interest and explicit residual; opening principal minus principal repayments equals closing principal. IRR solves discounted cash-flow sum equal to zero; report multiple roots or unresolved search coverage, never claim uniqueness without proof. Sensitivities bind parameter units and differentiation method; discontinuities require one-sided results or failure. Quantization occurs only at an authorized boundary and retains residual evidence.

## Qualification
Zero rate gives factor one; 100 times 4/5 equals 80; equal-period flows -100,230,-132 have two admissible yields 0.1 and 0.2. Test negative rates within domain, missing fixings, duplicate knots, insufficient precision, cancellation and deterministic partitioning. Resource budgets are supplied, not hardcoded business limits. Historical replay uses pinned conventions. Financial Mathematics consumes Common solvers and does not duplicate them.

## Batch 46 refinement
See [SOLVER-AND-CURVE-CONTRACT](SOLVER-AND-CURVE-CONTRACT.md) for the proposed interface and qualification obligations.


## Batch 54 — Financial semantics reconciliation

See `common/rust/crates/common/assurance/FINANCIAL-SEMANTICS-QUALIFICATION.md` for pinned source evidence and FS-01–10. Pricing requires validated domains, expiry and zero-volatility limits; retain compatibility exports.


## Batch 106 — Financial mathematical interfaces

FC-310–325 refined in `assurance/FINANCIAL-MATHEMATICAL-INTERFACE-CLOSURE.md` (Common-relative). 136 exact rational reference checks passed; no Rust tests. Explicit signed cash flows, zero-rate handling, multiple-root search coverage and typed failure required. No dependency or readiness promotion.
