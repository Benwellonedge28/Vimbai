# Exact numerical semantics

Proposed normative design. Controls FC-001–023, CO-01/05 and DA-02–08. No floating-point operations or conversions in the numerical implementation.

## Representation and equality
Represent finite decimals by signed arbitrary precision integer coefficient c and checked scale s, with value c × 10^(-s). Numeric equality ignores redundant trailing zeros; original scale and lexeme are separate evidence when required. Zero has one value identity. Exact rationals use reduced numerator and positive nonzero denominator. Integer and scale operations must detect representation exhaustion. Resource limits are supplied by execution policy, not fixed financial ceilings.

## Arithmetic
Addition aligns scales exactly, multiplication multiplies coefficients and adds scales with checked arithmetic. Division returns an exact rational unless a terminating decimal is representable under the requested representation. A reduced denominator containing only factors 2 and 5 terminates in base ten. Reject division by zero. No implicit quantization. Comparisons use exact arithmetic and must not rely on approximate conversion. A failed operation leaves caller state unchanged.

## Approximation and quantization
An approximation request declares domain, target error, rounding mode, resource budget and algorithm version. Return a decimal estimate and certified enclosing interval, or a typed failure. For a root solver, a sign-changing bracket alone is insufficient without continuity evidence; termination requires a justified enclosure and requested tolerance. Transcendental algorithms require domain checks and rigorous remainder bounds. Quantization to positive quantum q returns rounded value r and exact residual x-r; tie policy is explicit, including negative inputs. No NaN, infinity or default zero sentinel.

## Resource and reproducibility
Check scale alignment and coefficient growth before allocation. Exhaustion, cancellation and nonconvergence are distinct outcomes. Partitioned exact aggregation must equal sequential aggregation. Approximate aggregation must propagate error bounds; order dependence must be documented and controlled. Version algorithms and preserve historical evidence. Do not replace historical wire formats by this specification.

## Acceptance vectors
| Input | Required result |
|---|---|
| 0.1 + 0.2 | 0.3 exactly |
| 1/8 | 0.125 exactly |
| 1/3 | rational 1/3 or explicitly bounded approximation |
| 0/0 | undefined operation |
| -2.5, quantum 1, half-even | -2, residual -0.5 |
| -2.5, quantum 1, half-away | -3, residual 0.5 |
| log(0) | domain failure |
| exp(0) | 1 exactly |
| exhausted budget | failure, no successful partial result |

Independent verification must cover algebraic identities, scale extremes, negative ties, malformed inputs, enclosure validity, deterministic replay and cross-platform exact vectors. Tests and proofs are not yet executed.


## Batch 65 — collective numerical qualification
NC-01–12 in `assurance/NUMERICAL-CORRECTNESS-QUALIFICATION.md` extend existing exact numerical and monetary contracts with checked division, precision propagation, resource admission, specialist ownership and independent acceptance vectors. Existing Money remains canonical; legacy zero and float fallbacks require explicit migration. No implementation or D4 evidence; no new dependency edges.


## Batch 69 scalability reconciliation

Exact arithmetic must preflight coefficient and scale growth; approximate reductions require a declared merge topology and error bound. See SP-01,05,09.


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


## Batch 137 — Precision and resource propagation

Indexed 15 candidate tokens from the lexical type inventory; proposed shared precision, enclosure, quantization and budget rules in `assurance/PRECISION-UNCERTAINTY-RESOURCE-PROPAGATION.md`. 18225 Python reference assertions passed; no Rust execution or readiness promotion.
