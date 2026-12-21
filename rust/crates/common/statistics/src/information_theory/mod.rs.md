# Ownership

This file owns the information theory module surface contract for Statistics `information_theory`. Planned Rust target `src/information_theory/mod.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at source line 1247; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Expose the declared local contracts (`conditional_entropy`, `cross_entropy`, `entropy`, `jensen_shannon`, `kullback_leibler`, `mutual_information`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

```text
Qualified aggregate statistical categories
   ↓
information theory module surface
   ↓
Descriptive information measures only
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate information theory data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by snapshot revision, original partition ID and declared stable merge tree. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use bounded streaming/parallel work and make approximation and stopped states visible; maintain original partition outcome identity.

# Errors

Use typed DuplicatePartition / IncompatibleSketch / IncompleteCoverage / BudgetExhausted outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `distribution_ref`, `support`, `log_base`, `measure`, `qualification`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

Apply [D146-G](../../STATISTICS-ACCEPTANCE-146.md#d146-g) (NotRun) at this module boundary. Inject replay or missing qualified partition; merge must not hide incompleteness or duplicate data. Compare outcome, coverage and original input references.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/statistics/STATISTICS-DESIGN.md#L1247) declares this planned module, not an active implementation. Extend [D146-G](../../STATISTICS-ACCEPTANCE-146.md#d146-g) using isolated synthetic fixtures only.

Dispatch disclosed eligible categories to chosen descriptive metric only. Incompatible partition category edition does not qualify a metric result.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
