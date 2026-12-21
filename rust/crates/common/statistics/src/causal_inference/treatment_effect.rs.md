# Ownership

This file owns the treatment effect contract for Statistics `causal_inference`. Planned Rust target `src/causal_inference/treatment_effect.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 1179; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

For generic approved business/synthetic exposures only; distinguish estimand and association. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Declare the intervention, comparison arm, outcome basis and estimand before computing; incomplete outcome pairs do not silently enter the denominator.

# Integration

```text
Approved hypothetical or business study datasets
   ↓
treatment effect
   ↓
Causal estimates with limitations
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate causal inference data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by registered hypothesis/design and stable eligible group or pair key. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Keep qualified scope and test assumptions separate; expose insufficient statistical evidence without approximate certainty.

# Errors

Use typed UnqualifiedDesign / InsufficientData / Unidentified / UnsupportedTest outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `design_ref`, `estimand`, `assumptions`, `coverage`, `qualification`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): For paired synthetic branch order counts, treatment [5, Missing, 8] and comparison [3, 4, 7], qualifying two complete pairs yields mean difference 1.5 and one explicitly excluded pair, not an unconditional claims-of-effect result.

Shared acceptance context: Apply [D146-C](../../STATISTICS-ACCEPTANCE-146.md#d146-c) (NotRun) at this module boundary. Change tie, pairing or design basis; preserve rejected statuses and quantify independent effects. Compare outcome, coverage and original input references.
