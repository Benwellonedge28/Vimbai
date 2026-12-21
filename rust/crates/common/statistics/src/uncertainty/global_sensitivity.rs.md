# Ownership

This file owns the global sensitivity contract for Statistics `uncertainty`. Planned Rust target `src/uncertainty/global_sensitivity.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 1128; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Use approved statistical scenario scope and input domain, no general attack objectives. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Freeze declared business parameters, scenario grid and aggregation method; exclude or flag unknown scenarios without inventing completeness.

# Integration

```text
Qualified data, estimates and scenario outputs
   ↓
global sensitivity
   ↓
Uncertainty descriptors
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate uncertainty data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by snapshot revision, original partition ID and declared stable merge tree. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use bounded streaming/parallel work and make approximation and stopped states visible; maintain original partition outcome identity.

# Errors

Use typed DuplicatePartition / IncompatibleSketch / IncompleteCoverage / BudgetExhausted outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `estimate_ref`, `source`, `bound`, `method`, `coverage`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): A synthetic margin model evaluates three of four approved price-volume grid cells; merging a duplicate cell keeps coverage three of four and no qualified full-grid sensitivity summary; adding the missing distinct cell completes coverage.

Shared acceptance context: Apply [D146-G](../../STATISTICS-ACCEPTANCE-146.md#d146-g) (NotRun) at this module boundary. Inject replay or missing qualified partition; merge must not hide incompleteness or duplicate data. Compare outcome, coverage and original input references.
