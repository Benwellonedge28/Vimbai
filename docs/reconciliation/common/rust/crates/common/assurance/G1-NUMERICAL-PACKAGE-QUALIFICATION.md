# Batch 171 — G1 package and numerical ownership qualification

Fresh repository manifest: rust/crates/common/Cargo.toml, commit a8b5ac33941a5a008718c45c6771f0d78de503d3, blob e18af7884027933ae32f74721af173324037c3f8. Package vimbai_common inherits version, edition, license and authors; direct dependencies serde, serde_json, bigdecimal inherit workspace settings. No feature table in this manifest. Workspace feature resolution and actual imports not verified. Preserve package identity; do not introduce Python or new packages. Proposed internal modules are not existing source.

## Controlling type decisions (proposed)

Money remains existing authoritative representation; CurrencyAmount composes it. Decimal, BigInt, Rational, Scale and PrecisionContext belong to numeric; Enclosure is the proposed single uncertainty representation; Bounded is only a compatibility alias if semantics match. Matrix and MatrixShape belong to linear algebra; bounded matrices and vectors compose the shared enclosure semantics. ScalarFunction remains FC-022; differentiation consumes it. WorkBudget and NumericError use existing shared contracts, not specialist copies. No hidden I/O or reverse dependency into Ledger Core.

## Candidate admission matrix

- `src/numeric/differentiation/scalar.rs`: conditional; retain Batch 149 specific acceptance criteria; require owner approval, compiled interface, explicit feature visibility and independent Rust tests before admission.
- `src/numeric/differentiation/gradient.rs`: conditional; retain Batch 149 specific acceptance criteria; require owner approval, compiled interface, explicit feature visibility and independent Rust tests before admission.
- `src/numeric/differentiation/jacobian.rs`: conditional; retain Batch 149 specific acceptance criteria; require owner approval, compiled interface, explicit feature visibility and independent Rust tests before admission.
- `src/numeric/differentiation/hessian.rs`: conditional; retain Batch 149 specific acceptance criteria; require owner approval, compiled interface, explicit feature visibility and independent Rust tests before admission.
- `src/numeric/linear_algebra/shape.rs`: conditional; retain Batch 149 specific acceptance criteria; require owner approval, compiled interface, explicit feature visibility and independent Rust tests before admission.
- `src/numeric/linear_algebra/matrix.rs`: conditional; retain Batch 149 specific acceptance criteria; require owner approval, compiled interface, explicit feature visibility and independent Rust tests before admission.
- `src/numeric/linear_algebra/solve.rs`: conditional; retain Batch 149 specific acceptance criteria; require owner approval, compiled interface, explicit feature visibility and independent Rust tests before admission.
- `src/numeric/linear_algebra/decomposition.rs`: conditional; retain Batch 149 specific acceptance criteria; require owner approval, compiled interface, explicit feature visibility and independent Rust tests before admission.
- `src/numeric/optimisation/objective.rs`: conditional; retain Batch 149 specific acceptance criteria; require owner approval, compiled interface, explicit feature visibility and independent Rust tests before admission.
- `src/numeric/optimisation/constraints.rs`: conditional; retain Batch 149 specific acceptance criteria; require owner approval, compiled interface, explicit feature visibility and independent Rust tests before admission.
- `src/numeric/optimisation/termination.rs`: conditional; retain Batch 149 specific acceptance criteria; require owner approval, compiled interface, explicit feature visibility and independent Rust tests before admission.
- `src/numeric/differentiation/mod.rs`: conditional; retain Batch 149 specific acceptance criteria; require owner approval, compiled interface, explicit feature visibility and independent Rust tests before admission.
- `src/numeric/linear_algebra/mod.rs`: conditional; retain Batch 149 specific acceptance criteria; require owner approval, compiled interface, explicit feature visibility and independent Rust tests before admission.
- `src/numeric/optimisation/mod.rs`: conditional; retain Batch 149 specific acceptance criteria; require owner approval, compiled interface, explicit feature visibility and independent Rust tests before admission.
- `src/numeric/optimisation/search.rs`: conditional; retain Batch 149 specific acceptance criteria; require owner approval, compiled interface, explicit feature visibility and independent Rust tests before admission.

## Package qualification sequence

1. Inspect workspace manifest, lockfile, actual feature graph and all consumers before choosing dependencies. No inferred no_std support.
2. Bind existing Money and numeric representations before adding public interfaces. Check type identity across feature combinations.
3. Qualify differentiation and linear algebra independently; checked shape, conditioning and residual evidence required.
4. Qualify optimisation search separately from root solving; distinguish local candidate, certified optimum and unresolved outcomes. No silent convergence on exhaustion.
5. Compile supported target/feature combinations and check dependency direction, public API compatibility and independent vectors. Record exact commit and toolchain.

G1 remains open. Fifteen candidate paths do not collide with 487 canonical paths; no admission or implementation performed. No Rust tests executed.
