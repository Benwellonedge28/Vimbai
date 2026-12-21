# Ownership

This file owns the condition number contract for Statistics `linear_algebra`. Planned Rust target `src/linear_algebra/condition_number.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 1289; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Use approved floating statistical norm and diagnose near-singularity. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Couple the reported condition number to the real covariance norm convention and numerical tolerance; singular input cannot return a finite qualified diagnostic.

# Integration

```text
Qualified real-valued statistical matrix inputs
   ↓
condition number
   ↓
Established numerical library results
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate linear algebra data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved dataset/model version, feature order and explicitly qualified real numerical method. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use established statistical fitting libraries with bounded real numeric objectives and error evidence; no arbitrary encoded problems.

# Errors

Use typed Singular / Infeasible / NonConverged / UnsupportedMethod outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `matrix_ref`, `dimension`, `basis`, `conditioning`, `result`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): Under the 2-norm, diagonal covariance entries 1 and 4 give condition number 4. Replace 4 with 0 and require singular or infinite condition status, not a finite 4.

Shared acceptance context: Apply [D146-D](../../STATISTICS-ACCEPTANCE-146.md#d146-d) (NotRun) at this module boundary. Exercise qualified fit and rank-deficient synthetic case with checked numerical residual and stable error. Compare outcome, coverage and original input references.
