# Ownership

This file owns the sampling module surface contract for Statistics `sampling`. Planned Rust target `src/sampling/mod.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at source line 726; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Expose the declared local contracts (`cluster`, `finite_population_correction`, `importance_sampling`, `inclusion_probability`, `inverse_transform`, `multistage`, `probability_proportional_to_size`, `rejection_sampling`, `reservoir`, `sample_size`, `sampling_error`, `sampling_frame`, `sampling_plan`, `sampling_weight`, `sampling_with_replacement`, `sampling_without_replacement`, `simple_random`, `stratified`, `systematic`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

```text
Approved scoped frame and statistical seed
   ↓
sampling module surface
   ↓
Qualified sample indices and weights
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate sampling data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved method/profile, stable sample/run scope and explicit nonsecurity stream edition. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Bound chain/replicate states and store only nonsecurity simulation state; no ambient randomness.

# Errors

Use typed UnsupportedSampling / InvalidWeight / ConvergenceUnknown / BudgetExhausted outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `frame_ref`, `plan_ref`, `seed_ref`, `inclusion`, `coverage`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

Apply [D146-E](../../STATISTICS-ACCEPTANCE-146.md#d146-e) (NotRun) at this module boundary. Replay approved synthetic inputs with preserved seed/stream; incomplete work must not report exact complete outcome. Compare outcome, coverage and original input references.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/statistics/STATISTICS-DESIGN.md#L726) declares this planned module, not an active implementation. Extend [D146-E](../../STATISTICS-ACCEPTANCE-146.md#d146-e) using isolated synthetic fixtures only.

An approved plan needs one observation per two strata. Completing only first yields partial status without inventing representative second-stratum result.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
