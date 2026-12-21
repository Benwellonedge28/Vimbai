# Ownership

This file owns the bfgs contract for Statistics `optimisation`. Planned Rust target `src/optimisation/bfgs.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 1334; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Use established locally supported real statistical fitting, not global optimization claims. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

A local fitting result may be qualified only after a residual and stop check for the same sales-objective edition. Replay cannot change the dataset binding.

# Integration

```text
Approved pure statistical fitting objectives
   ↓
bfgs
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

File-specific proposed acceptance (NotRun): For a one-coefficient fit with reference minimum 3 and declared tolerance, require the terminal coefficient and residual to match that edition. Replaying the checkpoint with a new dataset edition fails before qualifying the result.

Shared acceptance context: Apply [D146-D](../../STATISTICS-ACCEPTANCE-146.md#d146-d) (NotRun) at this module boundary. Exercise qualified fit and rank-deficient synthetic case with checked numerical residual and stable error. Compare outcome, coverage and original input references.
