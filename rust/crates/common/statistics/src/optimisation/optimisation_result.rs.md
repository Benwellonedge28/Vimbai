# Ownership

This file owns the optimisation result contract for Statistics `optimisation`. Planned Rust target `src/optimisation/optimisation_result.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 1328; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Preserve feasibility/residual and no guarantee beyond approved fitting scope. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Couple fitted coefficients to model and sample editions, independently measured residual, feasibility and terminal status. Partial iterates are never a qualified fit.

# Integration

```text
Approved pure statistical fitting objectives
   ↓
optimisation result
   ↓
Bounded established backend outcomes
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate optimisation data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved dataset/model version, feature order and explicitly qualified real numerical method. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use established statistical fitting libraries with bounded real numeric objectives and error evidence; no arbitrary encoded problems.

# Errors

Use typed Singular / Infeasible / NonConverged / UnsupportedMethod outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `objective_ref`, `domain`, `constraints`, `budget`, `status`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): Save a feasible sales fit with residual 0 on sample S1, then run S2 to budget exhaustion; round-trip distinguishes the second run from the qualified S1 result even when last coefficients agree.

Shared acceptance context: Apply [D146-D](../../STATISTICS-ACCEPTANCE-146.md#d146-d) (NotRun) at this module boundary. Exercise qualified fit and rank-deficient synthetic case with checked numerical residual and stable error. Compare outcome, coverage and original input references.
