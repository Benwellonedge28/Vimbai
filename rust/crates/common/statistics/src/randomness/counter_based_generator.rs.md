# Ownership

This file owns the counter based generator contract for Statistics `randomness`. Planned Rust target `src/randomness/counter_based_generator.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 1086; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Use established seeded non-cryptographic simulation library with scoped counters. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Use only a registered nonsecurity indexed replay backend for business demand simulation. Include logical case identity and the exact supplied drawing index in the reproducibility contract.

# Integration

```text
Approved numeric simulation seed inputs
   ↓
counter based generator
   ↓
Reproducible nonsecurity statistical streams
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate randomness data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved method/profile, stable sample/run scope and explicit nonsecurity stream edition. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Bound chain/replicate states and store only nonsecurity simulation state; no ambient randomness.

# Errors

Use typed UnsupportedSampling / InvalidWeight / ConvergenceUnknown / BudgetExhausted outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `algorithm_ref`, `seed_ref`, `stream_id`, `position`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): Read synthetic scenario indices 0,1,2 in order and then 2,0,1; compare draws by index to the same fixed reference. Reject a restore from an unrecognized scope or edition without touching forecast results.

Shared acceptance context: Apply [D146-E](../../STATISTICS-ACCEPTANCE-146.md#d146-e) (NotRun) at this module boundary. Replay approved synthetic inputs with preserved seed/stream; incomplete work must not report exact complete outcome. Compare outcome, coverage and original input references.
