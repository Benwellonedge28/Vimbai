# Ownership

This file owns the quadratic programming contract for Statistics `optimisation`. Planned Rust target `src/optimisation/quadratic_programming.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 1340; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Delegate established convex real statistical fitting only. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

A qualified approximate result requires both independent feasibility and recorded residual bounds for the named real statistical quadratic objective.

# Integration

```text
Approved pure statistical fitting objectives
   ↓
quadratic programming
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

File-specific proposed acceptance (NotRun): For minimum squared deviation from a synthetic target 4 over coefficient interval [0,2], require coefficient 2 within declared residual tolerance and feasibility; disconnected bounds [3,2] cannot return a qualified fit.

Shared acceptance context: Apply [D146-D](../../STATISTICS-ACCEPTANCE-146.md#d146-d) (NotRun) at this module boundary. Exercise qualified fit and rank-deficient synthetic case with checked numerical residual and stable error. Compare outcome, coverage and original input references.
