# Ownership

This file owns the objective function contract for Statistics `optimisation`. Planned Rust target `src/optimisation/objective_function.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 1326; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Restrict to named approved statistical losses, no arbitrary encoded problems. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

The named squared-residual sales fit consumes only versioned business training rows and schema-qualified coefficients. Unsupported objective tags cannot dispatch executable objectives.

# Integration

```text
Approved pure statistical fitting objectives
   ↓
objective function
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

File-specific proposed acceptance (NotRun): For constant forecast 2 against eligible sales quantities [1,3], summed squared residual is 2 in squared units with both row IDs. Sending an unregistered objective returns UnsupportedMethod before evaluation.

Shared acceptance context: Apply [D146-D](../../STATISTICS-ACCEPTANCE-146.md#d146-d) (NotRun) at this module boundary. Exercise qualified fit and rank-deficient synthetic case with checked numerical residual and stable error. Compare outcome, coverage and original input references.
