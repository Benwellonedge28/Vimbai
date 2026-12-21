# Ownership

This file owns the planned `src/distributed/availability/mod.rs` responsibility from the [Database design](../../../DATABASE-DESIGN.md). Return separate routing reachability, consistency and writer states; partial availability is not full authority.

No implementation file exists at this planned path at the baseline.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 2501; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Return separate routing reachability, consistency and writer states; partial availability is not full authority. Bind authorized scope and the applicable `StoreId, PartitionId, AuthorityEpoch, FenceToken, ReadCut` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

Reconciliation rule: Availability facade reports process and actual service observation independently of storage or operation readiness. Direct child contracts: `availability_verification.rs`, `failover_binding.rs`, `primary_binding.rs`, `replica_binding.rs`, `split_brain_protection_binding.rs`.

# Integration

```text
Current topology and authorized fencing decision
   ↓
Database adapter distributed/availability/mod
   ↓
Qualified route or refused mutation
```

Unsupported semantically important capability must be refused or use a separately approved equivalent path; preserve legacy routes until parity is verified.

# Scalability

No semantic limit is imposed on total scoped history. Use bounded configurable pages and resource budgets, expose explicit incomplete/continuation state when a cut cannot be fully consumed.

# Determinism

Use immutable logical IDs, effective scope, accepted epoch and stable cut. The same admitted evidence yields equivalent logical decision irrespective of provider order. Do not infer fresh authority, completion or business value from clock order or transport acknowledgments.

# Resource safety

Use safe Rust, cancellation-aware planning and bounded allocation. Stage writes or publications and revalidate required authority at the commit boundary; interruption after submit preserves original key for lookup.

# Errors

Distinguish `StaleWriter, RouteConflict or IncomparableCut` and invalid input. Avoid disclosure of private IDs or values; return original-key reconciliation for unknown outcomes rather than assuming committed or aborted.

# Serialization

Version the applicable `StoreId, PartitionId, AuthorityEpoch, FenceToken, ReadCut` with safe references, typed exact Money/quantity and original revisions. Preserve absent, explicit null and zero and do not include private payload or credentials in evidence.

# Testing

File-specific proposed acceptance (NotRun): Fake process healthy with backend unavailable; report distinct statuses and no verified operation.

Run [DB110-04](../../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-04) plus positive/negative checks on the module rule: Return separate routing reachability, consistency and writer states; partial availability is not full authority. Verify exact expected scope and effects. New behavior remains NotRun.
