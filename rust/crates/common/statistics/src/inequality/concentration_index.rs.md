# Ownership

This file owns the concentration index contract for Statistics `inequality`. Planned Rust target `src/inequality/concentration_index.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at source line 1219; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Keep ordered reference dimension and compatible weights. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

```text
Approved aggregate de-identified economic records
   ↓
concentration index
   ↓
Distributional measures
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate inequality data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by snapshot revision, original partition ID and declared stable merge tree. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use bounded streaming/parallel work and make approximation and stopped states visible; maintain original partition outcome identity.

# Errors

Use typed DuplicatePartition / IncompatibleSketch / IncompleteCoverage / BudgetExhausted outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `dataset_ref`, `weights`, `measure`, `base`, `coverage`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

Apply [D146-G](../../STATISTICS-ACCEPTANCE-146.md#d146-g) (NotRun) at this module boundary. Inject replay or missing qualified partition; merge must not hide incompleteness or duplicate data. Compare outcome, coverage and original input references.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/statistics/STATISTICS-DESIGN.md#L1219) declares this planned module, not an active implementation. Extend [D146-G](../../STATISTICS-ACCEPTANCE-146.md#d146-g) using isolated synthetic fixtures only.

Constant synthetic outcome across qualified ordered ranks yields zero. Missing rank stays incomplete rather than being determined from the observed outcome.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
