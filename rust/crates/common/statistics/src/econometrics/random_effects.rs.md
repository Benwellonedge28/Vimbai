# Ownership

This file owns the random effects contract for Statistics `econometrics`. Planned Rust target `src/econometrics/random_effects.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 1193; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Declare independence and variance assumptions, not automatically appropriate. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Bind the covariance and group-effect independence assumptions to the supplied panel and method edition; a fit does not independently prove those assumptions.

# Integration

```text
Qualified economic time and panel data
   ↓
random effects
   ↓
Pure econometric fit results
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate econometrics data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by registered hypothesis/design and stable eligible group or pair key. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Keep qualified scope and test assumptions separate; expose insufficient statistical evidence without approximate certainty.

# Errors

Use typed UnqualifiedDesign / InsufficientData / Unidentified / UnsupportedTest outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `model_ref`, `series_ref`, `basis`, `diagnostics`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): Given three retail branches observed over two periods, preserve six group-time IDs and one declared covariance basis. Remove the independence declaration and require unqualified model status instead of a default independence claim.

Shared acceptance context: Apply [D146-C](../../STATISTICS-ACCEPTANCE-146.md#d146-c) (NotRun) at this module boundary. Change tie, pairing or design basis; preserve rejected statuses and quantify independent effects. Compare outcome, coverage and original input references.
