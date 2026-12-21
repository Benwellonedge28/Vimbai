# Ownership

This file owns the distributed simulation contract for Statistics `distributed`. Planned Rust target `src/distributed/distributed_simulation.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 1414; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Keep immutable scenario/version and unique stream ranges. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Use disjoint manifest partition identities and preserve checkpoint coverage; a repeated acknowledgement cannot count a partition twice.

# Integration

```text
Authorized disjoint statistical partitions
   ↓
distributed simulation
   ↓
Deterministic merged outcomes
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate distributed data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by snapshot revision, original partition ID and declared stable merge tree. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use bounded streaming/parallel work and make approximation and stopped states visible; maintain original partition outcome identity.

# Errors

Use typed DuplicatePartition / IncompatibleSketch / IncompleteCoverage / BudgetExhausted outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `partition_ref`, `dataset_ref`, `edition`, `merge_order`, `coverage`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): Merge two non-security inventory simulations with four and six completed draws. Replay the six-draw result and remain at ten; a conflicting newer payload for the same revision and partition cannot qualify completion.

Shared acceptance context: Apply [D146-G](../../STATISTICS-ACCEPTANCE-146.md#d146-g) (NotRun) at this module boundary. Inject replay or missing qualified partition; merge must not hide incompleteness or duplicate data. Compare outcome, coverage and original input references.
