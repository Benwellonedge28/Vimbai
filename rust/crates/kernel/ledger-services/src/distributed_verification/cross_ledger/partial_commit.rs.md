# Ownership

This file owns the Ledger Services `distributed_verification/cross_ledger/partial_commit` contract for authorized distributed ledger reviewer. Its source destination, `rust/crates/kernel/ledger-services/src/distributed_verification/cross_ledger/partial_commit.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../../LEDGER-SERVICES-DESIGN.md) at source line 1053; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

A committed participant plus unavailable evidence from another is partial-known, never all-success or all-aborted.

Compare compatible owner positions and retain incomplete per-side outcomes.

Reconciliation rule: A grouped read result retains independently observed participant grades and incomplete overall coverage.

# Integration

```text
partition and participant evidence from independent owner ports
   ↓
rust/crates/kernel/ledger-services/src/distributed_verification/cross_ledger/partial_commit.rs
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

Historical named case `LS97-05` (NotRun), exact verified owner master line 12334; [owner master](../../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): Two synthetic participant outcomes are observed and unavailable; summary is partial-known, not all-success or rollback.

[LS97-05 acceptance](../../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, vary epoch or remove one participant outcome while preserving equal reported offsets. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `partial_commit.rs`. Tested by `one_side_committed_and_one_unknown_is_partly_known`. The ledger kernel's own types are reused rather than made again.
