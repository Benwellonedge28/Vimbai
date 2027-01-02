# Ownership

This file owns the Ledger Services `distributed_verification/mod` contract for authorized distributed ledger reviewer. Its source destination, `rust/crates/kernel/ledger-services/src/distributed_verification/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 1037; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose evidence comparison across replica/partition boundaries without implementing replication or consensus.

Compare compatible owner positions and retain incomplete per-side outcomes.

Reconciliation rule: Distributed comparison facade retains each observed endpoint's grade and source lineage separately. Direct child contracts: `authority_reference.rs`, `checkpoint_comparison.rs`, `conflicting_segments.rs`, `finality_evidence.rs`, `history_comparison.rs`, `missing_segments.rs`, `partition_reference.rs`, `replica_divergence.rs`, `replica_reference.rs`, `replica_snapshot.rs`, `replica_watermark.rs`, `verification_report.rs`.

# Integration

```text
partition and participant evidence from independent owner ports
   ↓
rust/crates/kernel/ledger-services/src/distributed_verification/mod.rs
   ↓
authorized distributed ledger reviewer
```

Logical typed contract: AuthorityEpoch, PartitionId, ContiguousCut, ParticipantOutcome, Scope. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped distributed verification work. Use bounded parallel reads and carry explicit missing participants without inferring a final distributed outcome. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Use bounded parallel reads and carry explicit missing participants without inferring a final distributed outcome. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for IncomparableEpoch, CoverageGap, PartialOutcome. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with AuthorityEpoch, PartitionId, ContiguousCut, ParticipantOutcome, Scope. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

Historical named case `LS97-05` (NotRun), exact verified owner master line 12334; [owner master](../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): Two observed replicas at position 8 use distinct lineages and another endpoint unavailable; output independent descriptors without group finality claim.

[LS97-05 acceptance](../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, vary epoch or remove one participant outcome while preserving equal reported offsets. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `mod.rs`. The ledger kernel's own types are reused rather than made again.
