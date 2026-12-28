# Life-contingent mathematical models

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

## Assumption evidence
Pin mortality table, age basis, improvement model, transition convention, calendar, discount basis and effective/recorded times. Historical revisions are immutable. Unknown age or missing assumption fails explicitly; no automatic extrapolation. Validate qx in [0,1], nonnegative lx and nonincreasing survival under the declared table convention.

## Survival and multi-state projection
For discrete periods, survival is product of conditional survival probabilities (1-qx). Multi-state transition matrices have nonnegative entries and rows summing to one; propagate state vector by matrix multiplication with exact rational or bounded decimal arithmetic. Absorbing states remain absorbing. Fractional age interpolation requires a named convention. Competing risks must conserve probability mass; do not sum incompatible marginal probabilities.

## Expected benefits and annuities
Expected present value is sum over times and states of probability times benefit times discount factor. Payment timing, currency, contingencies and expense assumptions are explicit. Unknown trigger is unresolved, not zero. Expected benefits are not settled cash flows or ledger entries. Experience comparisons bind exposure and event counts; zero exposure makes rate undefined. Assumption changes require external approval, never automatic adoption.

## Qualification and assurance
Certain survival reduces to ordinary annuity; zero event probability yields zero expected benefit; two-period survival equals conditional product; death cannot transition to alive in an absorbing model. Test invalid tables, missing ages, revised assumptions, mass conservation, extreme horizons and exhausted precision. Result evidence binds inputs, model and assumption editions, error bounds and limitations. No claim of actuarial certification, accounting recognition or insurance administration.

## Batch 46 refinement
See [CONTINGENT-PROJECTION-CONTRACT](CONTINGENT-PROJECTION-CONTRACT.md) for the proposed interface and qualification obligations.


## Batch 107 — statistical and actuarial refinement
See `assurance/STATISTICAL-ACTUARIAL-INTERFACE-CLOSURE.md` for 18 individual contract dispositions, source evidence and 194 reference checks. Preserve distinct probability and monetary types, stable tail interfaces, immutable assumption editions and explicit incomplete results. No Rust tests, new dependency edges or D4 promotion. Baseline 300 findings, 487 contracts, 573 provisional edges and 187 incomplete contracts retained.
