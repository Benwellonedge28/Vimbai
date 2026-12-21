<!-- Src Numerical module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named numerical module interfaces, including `approximation_evidence.rs`, `convergence_status.rs`, `numerical_backend_reference.rs`, `numerical_validation.rs`, `precision_policy.rs`, `random_seed_reference.rs`, `rounding_boundary.rs`, `solver_configuration.rs`. The pinned owner design declares `src/numerical/mod.rs` at line 1010.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Valuation coordinates typed inputs and evidence; reusable numerical routines go to Calculations. Market-based, model-derived and indicative values must remain distinct. Expose only the mapped local interfaces: `approximation_evidence.rs`, `calculation_context.rs`, `convergence_status.rs`, `numerical_backend_reference.rs`, `numerical_validation.rs`, `precision_policy.rs`, `random_seed_reference.rs`, `rounding_boundary.rs`, `solver_configuration.rs`, `tolerance.rs`. Importing the module makes no provider call and records no financial effect. Expose each previously verified child interface only in its declared role: `approximation_evidence.rs`, `convergence_status.rs`, `numerical_backend_reference.rs`, `numerical_validation.rs`, `precision_policy.rs`, `random_seed_reference.rs`, `rounding_boundary.rs`, `solver_configuration.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved method edition and verified or labelled market inputs
   ↓
Src Numerical module boundary
   ↓
pure calculation owner and reviewed results
~~~

# Scalability

No semantic limit is imposed on eligible numerical module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MethodUnsupported`, `CurveGap`, `UndefinedCalculation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `method_edition`, `curve_snapshot`, `numeric_context`, `assumption_ref`, `output_unit`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A discount curve has no permitted tenor covering one cash flow. Report incomplete unless explicit approved interpolation is supported; do not fabricate a discount rate. In a synthetic composition fixture, import each previously qualified child (`approximation_evidence.rs`, `convergence_status.rs`, `numerical_backend_reference.rs`, `numerical_validation.rs`, `precision_policy.rs`, `random_seed_reference.rs`, `rounding_boundary.rs`, `solver_configuration.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
