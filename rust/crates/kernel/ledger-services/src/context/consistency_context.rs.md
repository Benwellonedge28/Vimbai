# Ownership

This file owns the Ledger Services `context/consistency_context` contract for owner ports and Ledger Services workflow. Its source destination, `rust/crates/kernel/ledger-services/src/context/consistency_context.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 225; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own chart policy, domain accounting treatment, authorization decisions, exact numeric primitives, canonical ledger effects, or database isolation. Read those from their owning services; this module composes them for its declared result.

# Invariants

Represent desired grade separately from the actual awarded storage and coverage grade.

Historic evidence does not carry present authorization; enforce the current caller and scope on resume.

Reconciliation rule: Requested read consistency and independently observed consistency grade are separate fields.

# Integration

```text
authenticated caller, approved policy and adapter cut
   ↓
rust/crates/kernel/ledger-services/src/context/consistency_context.rs
   ↓
owner ports and Ledger Services workflow
```

Logical typed contract: CallerContext, Scope, BookIdentity, PolicyEdition, RecordingCut. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped context work. Do not persist credentials in checkpoints; release leases on timeout or cancellation. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Do not persist credentials in checkpoints; release leases on timeout or cancellation. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for Forbidden, ScopeMismatch, ExpiredSnapshot. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with CallerContext, Scope, BookIdentity, PolicyEdition, RecordingCut. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

Historical named case `LS96-06` (NotRun), exact verified owner master line 12358; [owner master](../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): A synthetic read requests snapshot grade but observation unavailable; return requested snapshot and unknown actual grade.

[LS96-06 acceptance](../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, restart under the same historical cut after caller access changes and prove no records are disclosed under invalid scope. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `consistency_context.rs`. Tested by `a_requested_snapshot_with_no_observation_is_unknown_and_not_met`. The ledger kernel's own types are reused rather than made again.
