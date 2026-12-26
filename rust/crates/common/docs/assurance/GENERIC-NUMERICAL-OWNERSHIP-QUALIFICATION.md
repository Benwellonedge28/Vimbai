# Batch 116 — Numerical ownership qualification

## Evidence and scope
Fresh complete common/src/lib.rs at commit a8b5ac33941a5a008718c45c6771f0d78de503d3, blob 73ad8040a697df04af553b24bb660f5b624d1a4a: public modules expose legacy helpers, not a dedicated differentiation or matrix interface. This is not a workspace-wide absence proof. The archive register has no dedicated generic differentiation or linear algebra file among FC-001–023. Do not pretend the root solver contract supplies matrix decomposition. Preserve 487 IDs and 573 provisional edges; new paths require explicit register extension approval.

## Proposed interface ownership
Generic numerical mechanisms belong to Common numeric; financial derivative interpretation belongs to Financial Mathematics, regression model and inference to Statistics, pricing sensitivities to Valuation, contingent models to Actuarial. Runtime supplies execution budgets, not mathematical decisions. No Ledger Core changes.

Proposed future paths (unregistered, not approved): src/numeric/differentiation/{mod,scalar,gradient,jacobian,hessian}.rs; src/numeric/linear_algebra/{mod,shape,matrix,solve,decomposition}.rs; src/numeric/optimisation/{mod,objective,constraints,termination}.rs. Assess whether a vetted dependency can supply mechanisms before implementing algorithms. No new Cargo dependency selected.

## Interface requirements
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

## Executed reference checks
Python Fraction: 625 quadratic cases, two exact central-difference identities each; 4464 nonsingular 2x2 systems recovered by exact determinant formula; 129 singular coefficient matrices excluded from unique-solution cases. These are arithmetic references, not tests of a production differentiation or decomposition algorithm. Acceptance additionally requires nonsmooth functions, domain boundaries, rectangular Jacobians, rank deficiency, ill-conditioning, sparse matrices, cancellation, deterministic pivoting, infeasible optimisation and budget exhaustion.

## Disposition
Ownership proposal only; FC-320 and FC-334 provider gaps remain open. All 187 incomplete contracts retain status. No Rust tests, no source changes, no new dependency edges.


## Batch 121 — Package allocation proposal

See `assurance/CANONICAL-PACKAGE-ALLOCATION.md` for all 487 path allocations and fourteen unregistered numerical proposals. Retain one vimbai_common package with internal modules pending explicit approval; no new Cargo dependencies, canonical IDs or edges. G1 remains open.


## Batch 134 — Numerical extension proposals

14 proposed paths individually specified in `assurance/NUMERICAL-EXTENSION-CONTRACT-QUALIFICATION.md` (11 function contracts, 3 assembly contracts). No canonical path collisions detected; no new IDs or edges admitted. Optimisation search-driver ownership remains open. Fresh root module evidence; no compilation or test execution. Canonical register remains 487.


## Batch 149 — Numerical extension admission decisions

Fourteen existing candidate paths conditionally retained; none admitted. Proposed fifteenth candidate `src/numeric/optimisation/search.rs` owns generic search, distinct from FC-022 root solving, FC-322 IRR and FC-334 regression. See `assurance/NUMERICAL-EXTENSION-ADMISSION-DECISIONS.md`. Canonical register remains 487; no new edges or gate closure. Archive-based evidence only.
