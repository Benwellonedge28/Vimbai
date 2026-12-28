# Numerical primitive prerequisite closure — Batch 101

Pinned repository evidence: `rust/crates/common/src/numbers.rs`, commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, blob `527a3822d8574b88cd0b90a815371336839bcd29`. Complete returned file inspected. `round_dp` passes nonfinite values through and falls back to original on parse failure; `money` fixes scale at two; `python_float` is legacy presentation. Existing tests document binary-float compatibility, not exact decimal arithmetic. Preserve compatibility only at explicit legacy boundaries.

## Individual proposed bindings

| Consumer | Existing responsibility | Refined provider contracts | Semantic qualification |
|---|---|---|---|
| FC-042 | Shared opaque scalar and marker types | FC-001 `src/numeric/decimal/representation.rs` | Opaque scalar wraps validated decimal without changing equality. |
| FC-069 | Accumulate compatible exact values | FC-004 `src/numeric/decimal/arithmetic.rs` | Exact addition fold; incompatible semantics rejected before accumulation. |
| FC-077 | Represent exact elapsed duration | FC-001 `src/numeric/decimal/representation.rs` | Exact magnitude; unit semantics remain temporal. |
| FC-160 | Directed rate evidence | FC-008 `src/numeric/fractions/rational.rs` | Positive rational rate; direction remains Currency. |
| FC-161 | Historical legal denomination transition | FC-008 `src/numeric/fractions/rational.rs` | Positive exact redenomination ratio. |
| FC-162 | Currency-specific conversion boundary policy | FC-016 `src/numeric/rounding/quantization.rs`, FC-017 `src/numeric/rounding/residual.rs` | Explicit quantum and residual conservation. |
| FC-164 | Versioned denomination relationships | FC-008 `src/numeric/fractions/rational.rs` | Exact subdivision ratios; graph consistency remains Currency. |
| FC-168 | Affine absolute quantity conversion | FC-008 `src/numeric/fractions/rational.rs`, FC-004 `src/numeric/decimal/arithmetic.rs` | Exact affine scale and offset; absolute versus difference validated by Units. |
| FC-169 | Evidence-dependent cross-dimension conversion | FC-008 `src/numeric/fractions/rational.rs`, FC-018 `src/numeric/approximation/error_bounds.rs` | Exact contextual ratio or certified enclosure. |
| FC-170 | Exact same-dimension scale conversion | FC-008 `src/numeric/fractions/rational.rs` | Exact multiplicative scale. |
| FC-172 | Canonical dimensional algebra | FC-006 `src/numeric/integer/checked.rs` | Checked exponent addition and subtraction. |
| FC-186 | Exact day-count convention | FC-008 `src/numeric/fractions/rational.rs` | Exact year fraction; convention remains Calendar. |
| FC-247 | Format exact numeric values | FC-016 `src/numeric/rounding/quantization.rs` | Display quantization only; original decimal unchanged. |
| FC-249 | Parse locale-specific numeric text | FC-002 `src/numeric/decimal/parsing.rs` | Locale layer normalizes validated text before strict decimal parsing. |
| FC-266 | Represent gross net and dry quantity basis | FC-008 `src/numeric/fractions/rational.rs` | Exact basis factor; evidence and unit checks remain specialist. |
| FC-291 | Describe derivative payoff expression | FC-001 `src/numeric/decimal/representation.rs`, FC-008 `src/numeric/fractions/rational.rs` | Exact strike and notional literals; payoff semantics remain Instruments. |
| FC-311 | Apply financial curve conventions | FC-021 `src/numeric/approximation/interpolation.rs` | Generic interpolation; curve convention remains Financial Mathematics. |
| FC-314 | Represent rate quotation conventions | FC-008 `src/numeric/fractions/rational.rs` | Exact rate quotation; compounding convention remains specialist. |
| FC-317 | Apply authorized financial result quantization | FC-016 `src/numeric/rounding/quantization.rs`, FC-017 `src/numeric/rounding/residual.rs`, FC-018 `src/numeric/approximation/error_bounds.rs` | Quantize only when enclosure supports unique result; otherwise unresolved. |
| FC-320 | Calculate financial sensitivity | FC-018 `src/numeric/approximation/error_bounds.rs`, FC-011 `src/numeric/precision/context.rs` | Error enclosure and context; differentiation algorithm owner still open. |
| FC-322 | Solve cash-flow yield equation | FC-022 `src/numeric/approximation/solvers.rs` | Bracketed roots; financial root search and selection remain specialist. |
| FC-324 | Compute discount and accumulation factors | FC-023 `src/numeric/approximation/transcendental.rs`, FC-008 `src/numeric/fractions/rational.rs` | Exact integer powers where possible; certified exp/log otherwise. |
| FC-329 | Compute descriptive moments | FC-008 `src/numeric/fractions/rational.rs`, FC-004 `src/numeric/decimal/arithmetic.rs` | Exact moments for exact inputs; statistical denominator policy remains specialist. |
| FC-330 | Evaluate continuous distribution functions | FC-018 `src/numeric/approximation/error_bounds.rs`, FC-023 `src/numeric/approximation/transcendental.rs` | Certified approximation primitives; distribution algorithms remain Statistics. |
| FC-331 | Evaluate discrete probability masses | FC-008 `src/numeric/fractions/rational.rs` | Exact mass where representable; bounded approximation separately qualified. |
| FC-334 | Fit qualified regression model | FC-022 `src/numeric/approximation/solvers.rs` | Conditional only: root solver is not a general regression solver; linear algebra provider open. |
| FC-339 | Validate probability weights | FC-008 `src/numeric/fractions/rational.rs`, FC-018 `src/numeric/approximation/error_bounds.rs` | Exact or bounded normalization; reject invalid probability weights. |
| FC-341 | Compute convention-specific quantiles | FC-021 `src/numeric/approximation/interpolation.rs` | Interpolation with explicit quantile convention. |
| FC-343 | Specify reproducible sampling stream | FC-006 `src/numeric/integer/checked.rs`, FC-007 `src/numeric/integer/conversion.rs` | Checked draw indices; PRNG algorithm and stream contract remain Statistics. |
| FC-344 | Construct qualified uncertainty intervals | FC-018 `src/numeric/approximation/error_bounds.rs` | Numerical enclosure is not statistical coverage; inference method remains Statistics. |
| FC-376 | Normalize quote units and basis losslessly | FC-008 `src/numeric/fractions/rational.rs`, FC-004 `src/numeric/decimal/arithmetic.rs` | Exact quote basis conversion; currency/unit compatibility external to numeric. |
| FC-398 | Apply explicit result quantisation through shared arithmetic | FC-016 `src/numeric/rounding/quantization.rs`, FC-017 `src/numeric/rounding/residual.rs`, FC-018 `src/numeric/approximation/error_bounds.rs` | Unique rounded result across interval or unresolved. |

## Admission and counterexamples

Proposed interfaces: exact decimal construction from coefficient and signed scale; reduced rational construction with nonzero denominator; checked arithmetic returning exact decimal or rational; quantization returning value and exact residual; approximation returning a certified enclosure or typed failure. All accept explicit resource context where work can grow. No new package edges admitted. FC-320 and FC-334 require additional algorithm ownership decisions.

Reference vectors: 0.1 + 0.2 = 0.3; 1/3 remains rational; 2/6 normalizes to 1/3; 0/0 fails; half-even 2.675 at scale 2 gives 2.68 (unlike legacy binary-float 2.67); -2.5 half-even gives -2; 1/3 quantized to 0.33 leaves 1/300; 0 Celsius absolute gives 273.15 Kelvin; interval [2.674,2.676] cannot uniquely round to two decimals. Generic solver requires continuity evidence and bracket or typed failure; regression cannot be assumed to use it. Resource exhaustion never returns a successful partial authoritative result.

All 32 anchors remain pending executable qualification. No contract status changed; no Rust tests run. The 187 incomplete contracts and 573 provisional edges remain unchanged.


## Batch 116 — Generic numerical ownership

Differentiation request binds function/model revision, ordered variables, domain, derivative order, method, precision, step policy and budget. Return value or enclosure, error estimate qualification and evaluation count. Exact symbolic/automatic differentiation where supported; finite differences are approximations, not proof. Reject undefined or nonsmooth points unless a separately typed directional/subgradient contract is requested. Gradient length n; Jacobian m by n; Hessian n by n with symmetry only under appropriate smoothness. Never infer a zero derivative from failed evaluation.

Matrix request binds shape, scalar representation, layout, precision and units supplied by consumer. Checked shape products and allocation; zero-sized shapes explicitly specified. Solve Ax=b with rank, residual, conditioning evidence and method version; distinguish inconsistent, underdetermined, singular, ill-conditioned and exhausted. Do not form inverse by default. LU with pivoting for general square systems, QR for least squares, SVD/rank-revealing methods for rank deficiency, Cholesky only for verified positive definite matrices. Deterministic tie rules and reduction order; no silent regularisation. Regression owns model assumptions and inference, not generic decomposition.

Optimisation request binds objective, feasible domain, constraints, starting point, tolerance and budget. Return feasible candidate with residual and termination reason; distinguish local convergence, global certificate, infeasible, unbounded, invalid and budget exhausted. No claim of global optimality from local stationarity. Preserve exact money at domain boundaries; approximations require explicit quantisation and uncertainty.

## Existing contract refinements
- FC-004 `src/numeric/decimal/arithmetic.rs`: Checked scalar arithmetic; no matrix-specific duplicate arithmetic.
- FC-008 `src/numeric/fractions/rational.rs`: Exact rational reference arithmetic; not mandatory production matrix scalar.
- FC-011 `src/numeric/precision/context.rs`: Precision context includes derivative step and conditioning policy references.
- FC-018 `src/numeric/approximation/error_bounds.rs`: Error bounds distinguish certified enclosure from heuristic estimate.
- FC-019 `src/numeric/approximation/finite.rs`: Reject nonfinite intermediate results explicitly.
- FC-020 `src/numeric/approximation/tolerance.rs`: Separate residual, step, feasibility and conditioning tolerances.
- FC-022 `src/numeric/approximation/solvers.rs`: Scalar root solving remains distinct from linear systems and optimisation.
- FC-320 `src/financial_math/sensitivity/derivatives.rs`: Financial derivative semantics consume proposed generic derivative mechanism; provider unresolved.
- FC-334 `src/statistics/estimation/regression.rs`: Regression consumes proposed matrix mechanisms; inference and model diagnostics remain Statistics-owned.


See assurance/GENERIC-NUMERICAL-OWNERSHIP-QUALIFICATION.md for evidence, proposed unregistered paths and reference checks. No status promotion or new edges.
