# Batch 149 — Numerical extension admission decisions

**Settled on 2026-12-26.** The owner approved the fifteen files, and they are built: [rates of change](../../src/numeric/differentiation/mod.rs.md),
[matrices](../../src/numeric/linear_algebra/mod.rs.md) and [finding the best answer](../../src/numeric/optimisation/mod.rs.md). What follows is the history.

Archive-based review of Batch 134 contracts and Batch 148 type decisions. No fresh repository retrieval. Conditional design acceptance is not canonical admission.

| Candidate path | Disposition | Required qualification |
|---|---|---|
| `src/numeric/differentiation/scalar.rs` | Conditional | Reuse FC-022 ScalarFunction; certify derivative enclosure, reject abs at zero |
| `src/numeric/differentiation/gradient.rs` | Conditional | Bind multivariate trait once; coordinate order and domain checks |
| `src/numeric/differentiation/jacobian.rs` | Conditional | Rows outputs, columns inputs; stable output dimension |
| `src/numeric/differentiation/hessian.rs` | Conditional | Second differentiability evidence; no assumed symmetry |
| `src/numeric/linear_algebra/shape.rs` | Conditional | Checked dimensions and budget before allocation |
| `src/numeric/linear_algebra/matrix.rs` | Conditional | One Matrix owner; deterministic multiplication and enclosure |
| `src/numeric/linear_algebra/solve.rs` | Conditional | Distinguish inconsistent, nonunique, unique and unresolved; residual certificate |
| `src/numeric/linear_algebra/decomposition.rs` | Conditional | Method and pivot policy; reconstruction and rank evidence |
| `src/numeric/optimisation/objective.rs` | Conditional | Pure evaluation; objective direction and edition |
| `src/numeric/optimisation/constraints.rs` | Conditional | Three-way feasibility; no implicit tolerance |
| `src/numeric/optimisation/termination.rs` | Conditional | Distinguish convergence from exhaustion; no global claim |
| `src/numeric/differentiation/mod.rs` | Conditional | Assembly only; selective reexports |
| `src/numeric/linear_algebra/mod.rs` | Conditional | Assembly only; selective reexports |
| `src/numeric/optimisation/mod.rs` | Conditional | Assembly only; include search driver only after approval |

## Search-driver ownership decision (proposed)

FC-022 `src/numeric/approximation/solvers.rs` owns bracketed root enclosures, not general constrained optimisation. FC-322 owns IRR and FC-334 owns regression; neither may own generic search. Propose a fifteenth candidate `src/numeric/optimisation/search.rs`, distinct from these canonical paths. Do not assign an FC identifier or admit edges yet. It consumes objective, constraints, termination, precision, enclosure and budget contracts; optional derivative and matrix mechanisms are selected explicitly. No reverse dependencies.

Proposed interface: `search(problem: &OptimisationProblem, initial: &[Decimal], method: &SearchMethod, ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<SearchOutcome, NumericError>`. Problem and outcome definitions belong to search; objective and constraint definitions remain their respective owners. Outcome distinguishes certified optimum, local candidate, infeasibility with certificate, and unresolved; cancellation and exhaustion are explicit failures. No global optimality without proof. Charge evaluation and allocation before work; deterministic tie ordering; no hidden I/O.

Acceptance: quadratic (x-2)^2 on [0,4] has optimum 2; on [0,1] optimum 1; contradictory constraints require infeasibility evidence; zero budget cannot report convergence; nonconvex local candidate cannot claim global optimum. These are unexecuted specifications.

All fourteen prior paths remain conditional; fifteenth is a new proposal only. Bind Enclosure rather than competing Bounded type; qualify ScalarFunction at FC-022; verify visibility, trait coherence, dependency graph, independent tests and consumer compatibility before admission. No new IDs or edges.


## Batch 171 — G1 qualification

See `assurance/G1-NUMERICAL-PACKAGE-QUALIFICATION.md`. Fresh pinned Cargo manifest; 15 distinct candidate paths checked against 487 canonical paths. Proposed type and package decisions; G1 remains open. No source changes or dependency admission.


## Batch 188 — Conditional extension work packages

See `common/rust/crates/common/assurance/NUMERICAL-EXTENSION-IMPLEMENTATION-WORK-PACKAGES.md` for 15 individually prepared conditional paths. 487 canonical packages remain unchanged in scope; 502 combined paths are proposed, not admitted. No fresh source or Rust execution; all seven gates remain open.


## B408 — Unified candidate inventory and enclosure ownership

Six retained assurance inventories agree on the same 15 numerical extension paths. Compared all 487 canonical work-package paths and the three newer proposals; no exact path collisions. Combined planning inventory: 505 distinct paths (487 canonical, 15 earlier conditional, three newer proposed). This is not admission or evidence of physical repository files.

| Path | Status |
|---|---|
| `src/numeric/differentiation/gradient.rs` | Earlier conditional |
| `src/numeric/differentiation/hessian.rs` | Earlier conditional |
| `src/numeric/differentiation/jacobian.rs` | Earlier conditional |
| `src/numeric/differentiation/mod.rs` | Earlier conditional |
| `src/numeric/differentiation/scalar.rs` | Earlier conditional |
| `src/numeric/linear_algebra/decomposition.rs` | Earlier conditional |
| `src/numeric/linear_algebra/matrix.rs` | Earlier conditional |
| `src/numeric/linear_algebra/mod.rs` | Earlier conditional |
| `src/numeric/linear_algebra/shape.rs` | Earlier conditional |
| `src/numeric/linear_algebra/solve.rs` | Earlier conditional |
| `src/numeric/optimisation/constraints.rs` | Earlier conditional |
| `src/numeric/optimisation/mod.rs` | Earlier conditional |
| `src/numeric/optimisation/objective.rs` | Earlier conditional |
| `src/numeric/optimisation/search.rs` | Earlier conditional |
| `src/numeric/optimisation/termination.rs` | Earlier conditional |
| `src/numeric/rounding/allocation.rs` | Newer proposal |
| `src/statistics/probability/value.rs` | Newer proposal |
| `src/units/quantities/value.rs` | Newer proposal |

FC-018 remains the sole enclosure owner. Proposed generic Enclosure<T> must use a qualified, budgeted comparison contract, initially Decimal and Rational; private bounds and validated decoding; no unrestricted Ord requirement that bypasses budget. Construction establishes ordered bounds only. A producer must separately certify containment, precision and method evidence. Differentiation scalar/gradient/Jacobian/Hessian, matrix operations, solve/decomposition and optimisation search may consume this contract only after exact symbol binding; no separate Bounded result representation. Shape restrictions and admissible parameter bounds are distinct semantics. Assembly modules only selectively reexport. No generic enclosure or candidate path admitted; no FC IDs assigned.

Acceptance: compare rational endpoints exactly; reject reversed bounds and failed comparisons; reject malformed decoding; charge comparison and allocation before work; no containment claim solely from construction; no implicit conversion to Decimal. Candidate feature graph, Rust trait coherence, compilation and independent conformance remain open. No fresh repository retrieval.
