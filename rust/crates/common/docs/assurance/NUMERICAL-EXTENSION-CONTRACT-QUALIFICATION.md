# Batch 134 — Proposed numerical extension contracts

Fresh complete common/src/lib.rs at commit a8b5ac33941a5a008718c45c6771f0d78de503d3, blob 73ad8040a697df04af553b24bb660f5b624d1a4a: twelve legacy public modules, Money/MoneyError/service_id reexports, no numeric module declared. This does not prove absence elsewhere. Preserve existing exports. All signatures and types below are proposals, not compiled. No new FC identifiers or edges admitted.

Shared Decimal, Bounded, PrecisionContext, WorkBudget and NumericError must bind to existing canonical owners; MatrixShape and Matrix belong to linear algebra, function traits to differentiation, objective/constraint/termination types to optimisation. Borrow inputs; return owned results; no hidden I/O, global mutable state or financial policy. Charge work before allocation/evaluation; propagate cancellation and exhaustion without partial authoritative results.

## `src/numeric/differentiation/scalar.rs`

```rust
pub fn differentiate(f: &dyn ScalarFunction, x: &Decimal, ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<Bounded<Decimal>, NumericError>;
```

Use qualified analytic/automatic derivative or certified approximation; reject nondifferentiability and unbounded error.

Acceptance vector (proposed, not executed): x² at 3 gives 6; abs at 0 is nondifferentiable.

## `src/numeric/differentiation/gradient.rs`

```rust
pub fn gradient(f: &dyn MultivariateFunction, x: &[Decimal], ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<BoundedVector, NumericError>;
```

Preserve coordinate order and validate domain; reuse scalar derivative mechanism.

Acceptance vector (proposed, not executed): x²+3y at (2,1) gives (4,3).

## `src/numeric/differentiation/jacobian.rs`

```rust
pub fn jacobian(f: &dyn VectorFunction, x: &[Decimal], ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<BoundedMatrix, NumericError>;
```

Rows are outputs, columns inputs; validate stable output shape.

Acceptance vector (proposed, not executed): (x+y,xy) at (2,3) gives [[1,1],[3,2]].

## `src/numeric/differentiation/hessian.rs`

```rust
pub fn hessian(f: &dyn MultivariateFunction, x: &[Decimal], ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<BoundedMatrix, NumericError>;
```

Require second differentiability evidence; symmetry only when justified.

Acceptance vector (proposed, not executed): x²+xy+2y² gives [[2,1],[1,4]].

## `src/numeric/linear_algebra/shape.rs`

```rust
pub fn validate_shape(rows: usize, cols: usize, len: usize, budget: &mut WorkBudget) -> Result<MatrixShape, NumericError>;
```

Checked multiplication before allocation; explicit zero dimension policy.

Acceptance vector (proposed, not executed): 2 by 3 with 5 elements fails.

## `src/numeric/linear_algebra/matrix.rs`

```rust
pub fn multiply(a: &Matrix, b: &Matrix, ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<BoundedMatrix, NumericError>;
```

Validate inner dimension; deterministic reduction and checked allocation.

Acceptance vector (proposed, not executed): [[1,2]] times [[3],[4]] gives [[11]].

## `src/numeric/linear_algebra/solve.rs`

```rust
pub fn solve(a: &Matrix, b: &[Decimal], ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<LinearSolution, NumericError>;
```

Distinguish unique, inconsistent, nonunique and unresolved; certify residual; no implicit inverse.

Acceptance vector (proposed, not executed): [[2,0],[0,3]] with [4,9] gives [2,3].

## `src/numeric/linear_algebra/decomposition.rs`

```rust
pub fn decompose(a: &Matrix, method: &DecompositionMethod, ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<Decomposition, NumericError>;
```

Explicit method and pivot policy; report rank uncertainty and reconstruction bound.

Acceptance vector (proposed, not executed): Identity LU reconstructs identity; singular matrix cannot certify full rank.

## `src/numeric/optimisation/objective.rs`

```rust
pub fn evaluate_objective(f: &dyn Objective, x: &[Decimal], ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<Bounded<Decimal>, NumericError>;
```

Pure evaluation; explicit domain, objective direction and edition; no economic policy.

Acceptance vector (proposed, not executed): (x-2)² at 3 gives 1.

## `src/numeric/optimisation/constraints.rs`

```rust
pub fn assess_constraints(constraints: &[Constraint], x: &[Decimal], ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<Feasibility, NumericError>;
```

Distinguish feasible, infeasible and indeterminate enclosures; no silent tolerance.

Acceptance vector (proposed, not executed): x<=2 at 3 is infeasible.

## `src/numeric/optimisation/termination.rs`

```rust
pub fn assess_termination(state: &OptimisationState, policy: &TerminationPolicy, budget: &mut WorkBudget) -> Result<TerminationDecision, NumericError>;
```

Separate convergence, budget exhaustion, stagnation and infeasibility; no global optimum claim without certificate.

Acceptance vector (proposed, not executed): Exhausted budget never reports convergence solely from exhaustion.

## `src/numeric/differentiation/mod.rs`

Assembly only; direct children: `scalar.rs`, `gradient.rs`, `jacobian.rs`, `hessian.rs`. Selective reexports, no duplicate algorithms; parent numeric module integration and visibility require qualification.

## `src/numeric/linear_algebra/mod.rs`

Assembly only; direct children: `shape.rs`, `matrix.rs`, `solve.rs`, `decomposition.rs`. Selective reexports, no duplicate algorithms; parent numeric module integration and visibility require qualification.

## `src/numeric/optimisation/mod.rs`

Assembly only; direct children: `objective.rs`, `constraints.rs`, `termination.rs`. Selective reexports, no duplicate algorithms; parent numeric module integration and visibility require qualification.

## Admission blockers

Optimisation currently specifies evaluation, constraints and termination only; an actual optimisation search driver is not assigned by these 14 paths. Resolve whether an existing canonical solver can own it before adding another path. Derivative and matrix interfaces require qualified scalar representation, error bounds, precision and resource policy. Regression remains Statistics; financial sensitivity remains Financial Mathematics; measurement sensitivity remains Valuation. No reverse dependency into consumers or Ledger Core. Compile, test independent vectors, validate shape/overflow, numerical conditioning, deterministic reduction, cancellation and dependency direction before admission.


## Batch 149 — Numerical extension admission decisions

Fourteen existing candidate paths conditionally retained; none admitted. Proposed fifteenth candidate `src/numeric/optimisation/search.rs` owns generic search, distinct from FC-022 root solving, FC-322 IRR and FC-334 regression. See `assurance/NUMERICAL-EXTENSION-ADMISSION-DECISIONS.md`. Canonical register remains 487; no new edges or gate closure. Archive-based evidence only.
