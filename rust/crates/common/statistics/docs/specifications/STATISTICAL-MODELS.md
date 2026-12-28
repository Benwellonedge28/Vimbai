# Statistical mathematical models

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

## Observation and probability contract
Observations bind units, missingness, provenance and sampling design. Missing is not zero. Weights are nonnegative and sum to one exactly or with certified evidence; normalization is explicit. Discrete probabilities use rational arithmetic where possible. Continuous CDFs require bounded approximations, monotonicity and probability bounds. Density is not probability mass.

## Estimation and uncertainty
Mean is sum(w*x)/sum(w); population variance is sum(w*(x-mean)^2)/sum(w). Sample variance requires a declared sampling and degrees-of-freedom convention. Quantiles pin interpolation edition. Regression reports rank deficiency, residual diagnostics and model assumptions; no fabricated coefficients. Forecasts pin training cutoff, horizon and missing-data policy; prevent future leakage. Confidence, prediction and numerical error intervals remain distinct.

## Reproducible sampling
Pin algorithm edition, seed, stream and draw index. Partitioning must not change assigned draws. Simulation randomness is not cryptographic randomness. Scenario aggregation requires compatible units and qualified weights. Explicit resource budgets and convergence evidence govern approximation; exhausted computations cannot claim completion.

## Qualification
Mean of 1 and 3 is 2; population variance is 1; empty sample fails; fair binary mass is 1/2; singular regression reports rank deficiency; quantile midpoint of 1 and 3 is 2. Test invalid weights, tail accuracy, deterministic replay, missing observations and model revision. Statistics owns generic estimation, not financial risk decisions or actuarial assumptions.

## Batch 46 refinement
See [ESTIMATION-AND-REPLAY-CONTRACT](ESTIMATION-AND-REPLAY-CONTRACT.md) for the proposed interface and qualification obligations.


## Batch 54 — Financial semantics reconciliation

See `common/rust/crates/common/assurance/FINANCIAL-SEMANTICS-QUALIFICATION.md` for pinned source evidence and FS-01–10. Probability primitives require stable tails and independent accuracy vectors; pricing is a separate owner.


## Batch 107 — statistical and actuarial refinement
See `assurance/STATISTICAL-ACTUARIAL-INTERFACE-CLOSURE.md` for 18 individual contract dispositions, source evidence and 194 reference checks. Preserve distinct probability and monetary types, stable tail interfaces, immutable assumption editions and explicit incomplete results. No Rust tests, new dependency edges or D4 promotion. Baseline 300 findings, 487 contracts, 573 provisional edges and 187 incomplete contracts retained.
