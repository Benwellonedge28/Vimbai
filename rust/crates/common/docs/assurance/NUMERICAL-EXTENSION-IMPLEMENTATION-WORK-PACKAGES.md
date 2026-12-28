# Batch 188 — Conditional numerical extension implementation work packages

Source: Batch 187 archive, Batch 134 and 149 contracts. No fresh repository retrieval or Rust execution. All 15 paths conditional; no FC identifiers or edges admitted. Proposed Enclosure replaces Bounded in candidate signatures; vector/matrix bounds must compose the same representation, not duplicate it.

## Candidate 01: `src/numeric/differentiation/scalar.rs`

### Inherited proposal (historical; not approved)

```rust
pub fn differentiate(f: &dyn ScalarFunction, x: &Decimal, ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<Bounded<Decimal>, NumericError>;
```

Use qualified analytic/automatic derivative or certified approximation; reject nondifferentiability and unbounded error.

Acceptance vector (proposed, not executed): x² at 3 gives 6; abs at 0 is nondifferentiable.

### Implementation sequence

Bind FC-022 ScalarFunction; validate domain and differentiability; select certified method and propagate enclosure.

### Additional regression

Reject abs at zero and exhausted evaluation budget.

### Completion evidence

Bind actual provider types, verify visibility and dependency direction, compile supported Rust targets, execute independent acceptance and negative cases, record source/toolchain/fixture/log digests and reviewer. G1/G3/G6/G7 remain open. No reverse dependency into Ledger Core or specialist consumers.

## Candidate 02: `src/numeric/differentiation/gradient.rs`

### Inherited proposal (historical; not approved)

```rust
pub fn gradient(f: &dyn MultivariateFunction, x: &[Decimal], ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<BoundedVector, NumericError>;
```

Preserve coordinate order and validate domain; reuse scalar derivative mechanism.

Acceptance vector (proposed, not executed): x²+3y at (2,1) gives (4,3).

### Implementation sequence

Bind one multivariate trait; validate coordinate count; evaluate each coordinate with shared derivative mechanism.

### Additional regression

Reject changing coordinate dimension; verify coordinate permutation.

### Completion evidence

Bind actual provider types, verify visibility and dependency direction, compile supported Rust targets, execute independent acceptance and negative cases, record source/toolchain/fixture/log digests and reviewer. G1/G3/G6/G7 remain open. No reverse dependency into Ledger Core or specialist consumers.

## Candidate 03: `src/numeric/differentiation/jacobian.rs`

### Inherited proposal (historical; not approved)

```rust
pub fn jacobian(f: &dyn VectorFunction, x: &[Decimal], ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<BoundedMatrix, NumericError>;
```

Rows are outputs, columns inputs; validate stable output shape.

Acceptance vector (proposed, not executed): (x+y,xy) at (2,3) gives [[1,1],[3,2]].

### Implementation sequence

Validate output dimension before allocation; preserve row-output column-input orientation.

### Additional regression

Reject inconsistent output shape; verify rectangular Jacobian.

### Completion evidence

Bind actual provider types, verify visibility and dependency direction, compile supported Rust targets, execute independent acceptance and negative cases, record source/toolchain/fixture/log digests and reviewer. G1/G3/G6/G7 remain open. No reverse dependency into Ledger Core or specialist consumers.

## Candidate 04: `src/numeric/differentiation/hessian.rs`

### Inherited proposal (historical; not approved)

```rust
pub fn hessian(f: &dyn MultivariateFunction, x: &[Decimal], ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<BoundedMatrix, NumericError>;
```

Require second differentiability evidence; symmetry only when justified.

Acceptance vector (proposed, not executed): x²+xy+2y² gives [[2,1],[1,4]].

### Implementation sequence

Require second differentiability evidence; compute mixed partials without assuming symmetry.

### Additional regression

Reject unsupported second derivative; verify mixed partials.

### Completion evidence

Bind actual provider types, verify visibility and dependency direction, compile supported Rust targets, execute independent acceptance and negative cases, record source/toolchain/fixture/log digests and reviewer. G1/G3/G6/G7 remain open. No reverse dependency into Ledger Core or specialist consumers.

## Candidate 05: `src/numeric/linear_algebra/shape.rs`

### Inherited proposal (historical; not approved)

```rust
pub fn validate_shape(rows: usize, cols: usize, len: usize, budget: &mut WorkBudget) -> Result<MatrixShape, NumericError>;
```

Checked multiplication before allocation; explicit zero dimension policy.

Acceptance vector (proposed, not executed): 2 by 3 with 5 elements fails.

### Implementation sequence

Check rows times columns before reservation; validate length and explicit empty policy.

### Additional regression

Reject overflow and mismatched element count before allocation.

### Completion evidence

Bind actual provider types, verify visibility and dependency direction, compile supported Rust targets, execute independent acceptance and negative cases, record source/toolchain/fixture/log digests and reviewer. G1/G3/G6/G7 remain open. No reverse dependency into Ledger Core or specialist consumers.

## Candidate 06: `src/numeric/linear_algebra/matrix.rs`

### Inherited proposal (historical; not approved)

```rust
pub fn multiply(a: &Matrix, b: &Matrix, ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<BoundedMatrix, NumericError>;
```

Validate inner dimension; deterministic reduction and checked allocation.

Acceptance vector (proposed, not executed): [[1,2]] times [[3],[4]] gives [[11]].

### Implementation sequence

Use one matrix owner; validate shape and reserve output; reduce products in deterministic order.

### Additional regression

Reject incompatible shapes; verify identity and rectangular multiplication.

### Completion evidence

Bind actual provider types, verify visibility and dependency direction, compile supported Rust targets, execute independent acceptance and negative cases, record source/toolchain/fixture/log digests and reviewer. G1/G3/G6/G7 remain open. No reverse dependency into Ledger Core or specialist consumers.

## Candidate 07: `src/numeric/linear_algebra/solve.rs`

### Inherited proposal (historical; not approved)

```rust
pub fn solve(a: &Matrix, b: &[Decimal], ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<LinearSolution, NumericError>;
```

Distinguish unique, inconsistent, nonunique and unresolved; certify residual; no implicit inverse.

Acceptance vector (proposed, not executed): [[2,0],[0,3]] with [4,9] gives [2,3].

### Implementation sequence

Select qualified solver; distinguish unique, nonunique, inconsistent and unresolved; certify residual.

### Additional regression

Test singular consistent and inconsistent systems separately.

### Completion evidence

Bind actual provider types, verify visibility and dependency direction, compile supported Rust targets, execute independent acceptance and negative cases, record source/toolchain/fixture/log digests and reviewer. G1/G3/G6/G7 remain open. No reverse dependency into Ledger Core or specialist consumers.

## Candidate 08: `src/numeric/linear_algebra/decomposition.rs`

### Inherited proposal (historical; not approved)

```rust
pub fn decompose(a: &Matrix, method: &DecompositionMethod, ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<Decomposition, NumericError>;
```

Explicit method and pivot policy; report rank uncertainty and reconstruction bound.

Acceptance vector (proposed, not executed): Identity LU reconstructs identity; singular matrix cannot certify full rank.

### Implementation sequence

Bind explicit method and pivot policy; return reconstruction and rank evidence.

### Additional regression

Reject unsupported method; verify reconstruction and rank uncertainty.

### Completion evidence

Bind actual provider types, verify visibility and dependency direction, compile supported Rust targets, execute independent acceptance and negative cases, record source/toolchain/fixture/log digests and reviewer. G1/G3/G6/G7 remain open. No reverse dependency into Ledger Core or specialist consumers.

## Candidate 09: `src/numeric/optimisation/objective.rs`

### Inherited proposal (historical; not approved)

```rust
pub fn evaluate_objective(f: &dyn Objective, x: &[Decimal], ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<Bounded<Decimal>, NumericError>;
```

Pure evaluation; explicit domain, objective direction and edition; no economic policy.

Acceptance vector (proposed, not executed): (x-2)² at 3 gives 1.

### Implementation sequence

Bind objective direction and edition; validate domain; charge evaluation before execution.

### Additional regression

Reject out-of-domain input and nonfinite or uncertified result.

### Completion evidence

Bind actual provider types, verify visibility and dependency direction, compile supported Rust targets, execute independent acceptance and negative cases, record source/toolchain/fixture/log digests and reviewer. G1/G3/G6/G7 remain open. No reverse dependency into Ledger Core or specialist consumers.

## Candidate 10: `src/numeric/optimisation/constraints.rs`

### Inherited proposal (historical; not approved)

```rust
pub fn assess_constraints(constraints: &[Constraint], x: &[Decimal], ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<Feasibility, NumericError>;
```

Distinguish feasible, infeasible and indeterminate enclosures; no silent tolerance.

Acceptance vector (proposed, not executed): x<=2 at 3 is infeasible.

### Implementation sequence

Evaluate constraints with enclosure-aware three-way feasibility; preserve uncertainty.

### Additional regression

Boundary-straddling enclosure must be indeterminate.

### Completion evidence

Bind actual provider types, verify visibility and dependency direction, compile supported Rust targets, execute independent acceptance and negative cases, record source/toolchain/fixture/log digests and reviewer. G1/G3/G6/G7 remain open. No reverse dependency into Ledger Core or specialist consumers.

## Candidate 11: `src/numeric/optimisation/termination.rs`

### Inherited proposal (historical; not approved)

```rust
pub fn assess_termination(state: &OptimisationState, policy: &TerminationPolicy, budget: &mut WorkBudget) -> Result<TerminationDecision, NumericError>;
```

Separate convergence, budget exhaustion, stagnation and infeasibility; no global optimum claim without certificate.

Acceptance vector (proposed, not executed): Exhausted budget never reports convergence solely from exhaustion.

### Implementation sequence

Evaluate explicit stopping policy; distinguish stagnation, convergence, cancellation and exhaustion.

### Additional regression

Zero budget alone must not imply convergence.

### Completion evidence

Bind actual provider types, verify visibility and dependency direction, compile supported Rust targets, execute independent acceptance and negative cases, record source/toolchain/fixture/log digests and reviewer. G1/G3/G6/G7 remain open. No reverse dependency into Ledger Core or specialist consumers.

## Candidate 12: `src/numeric/differentiation/mod.rs`

### Inherited proposal (historical; not approved)

Assembly only; direct children: `scalar.rs`, `gradient.rs`, `jacobian.rs`, `hessian.rs`. Selective reexports, no duplicate algorithms; parent numeric module integration and visibility require qualification.

### Implementation sequence

Declare only four qualified differentiation children; selective reexports.

### Additional regression

Compile import tests and reject unintended public exports.

### Completion evidence

Bind actual provider types, verify visibility and dependency direction, compile supported Rust targets, execute independent acceptance and negative cases, record source/toolchain/fixture/log digests and reviewer. G1/G3/G6/G7 remain open. No reverse dependency into Ledger Core or specialist consumers.

## Candidate 13: `src/numeric/linear_algebra/mod.rs`

### Inherited proposal (historical; not approved)

Assembly only; direct children: `shape.rs`, `matrix.rs`, `solve.rs`, `decomposition.rs`. Selective reexports, no duplicate algorithms; parent numeric module integration and visibility require qualification.

### Implementation sequence

Declare only four qualified linear algebra children; selective reexports.

### Additional regression

Compile import tests and confirm single Matrix identity.

### Completion evidence

Bind actual provider types, verify visibility and dependency direction, compile supported Rust targets, execute independent acceptance and negative cases, record source/toolchain/fixture/log digests and reviewer. G1/G3/G6/G7 remain open. No reverse dependency into Ledger Core or specialist consumers.

## Candidate 14: `src/numeric/optimisation/mod.rs`

### Inherited proposal (historical; not approved)

Assembly only; direct children: `objective.rs`, `constraints.rs`, `termination.rs`. Selective reexports, no duplicate algorithms; parent numeric module integration and visibility require qualification.

### Implementation sequence

Declare objective, constraints and termination; search only after admission.

### Additional regression

Compile both qualified configurations; no orphan module.

### Completion evidence

Bind actual provider types, verify visibility and dependency direction, compile supported Rust targets, execute independent acceptance and negative cases, record source/toolchain/fixture/log digests and reviewer. G1/G3/G6/G7 remain open. No reverse dependency into Ledger Core or specialist consumers.

## Candidate 15: `src/numeric/optimisation/search.rs`

### Inherited proposal (historical; not approved)

FC-022 `src/numeric/approximation/solvers.rs` owns bracketed root enclosures, not general constrained optimisation. FC-322 owns IRR and FC-334 owns regression; neither may own generic search. Propose a fifteenth candidate `src/numeric/optimisation/search.rs`, distinct from these canonical paths. Do not assign an FC identifier or admit edges yet. It consumes objective, constraints, termination, precision, enclosure and budget contracts; optional derivative and matrix mechanisms are selected explicitly. No reverse dependencies.

Proposed interface: `search(problem: &OptimisationProblem, initial: &[Decimal], method: &SearchMethod, ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<SearchOutcome, NumericError>`. Problem and outcome definitions belong to search; objective and constraint definitions remain their respective owners. Outcome distinguishes certified optimum, local candidate, infeasibility with certificate, and unresolved; cancellation and exhaustion are explicit failures. No global optimality without proof. Charge evaluation and allocation before work; deterministic tie ordering; no hidden I/O.

Acceptance: quadratic (x-2)^2 on [0,4] has optimum 2; on [0,1] optimum 1; contradictory constraints require infeasibility evidence; zero budget cannot report convergence; nonconvex local candidate cannot claim global optimum. These are unexecuted specifications.

All fourteen prior paths remain conditional; fifteenth is a new proposal only. Bind Enclosure rather than competing Bounded type; qualify ScalarFunction at FC-022; verify visibility, trait coherence, dependency graph, independent tests and consumer compatibility before admission. No new IDs or edges.

### Implementation sequence

Compose objective, constraints and termination; select method explicitly; charge each evaluation; return evidence-qualified outcome.

### Additional regression

Test constrained quadratic, contradictory constraints, exhaustion and local-only result.

### Completion evidence

Bind actual provider types, verify visibility and dependency direction, compile supported Rust targets, execute independent acceptance and negative cases, record source/toolchain/fixture/log digests and reviewer. G1/G3/G6/G7 remain open. No reverse dependency into Ledger Core or specialist consumers.
