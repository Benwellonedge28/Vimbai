<!-- Statistics distributed result evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the distributed result evidence contract for Statistics `distributed`. Planned Rust target `src/distributed/distributed_result_evidence.rs`. The pinned Statistics design declares it at source line 1377; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Retain partition provenance and actual coverage, not count alone. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Authorized disjoint statistical partitions
   ↓
Statistics distributed result evidence contract
   ↓
Deterministic merged outcomes
~~~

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

**Proposed; NotRun.** **Streaming, duplicate partitions and approximate accuracy (NotRun).** Partition same scoped eligible [1,3,5] into P1 [1,3] and P2 [5]. Recombine once to reproduce mean 3 and declared variance; replay original P1 must not change the result. A conflicting partition reuse or watermark gap remains unresolved and cannot look complete. Sketch approximations include selected accuracy and compatibility bounds. Verify the distributed result evidence result tracks its own scoped evidence; an unavailable owner result stays unresolved.
