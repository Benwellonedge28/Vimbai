# Ownership

This file owns the Ledger Services `context/evidence_context` contract for owner ports and Ledger Services workflow. Its source destination, `rust/crates/kernel/ledger-services/src/context/evidence_context.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 227; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own chart policy, domain accounting treatment, authorization decisions, exact numeric primitives, canonical ledger effects, or database isolation. Read those from their owning services; this module composes them for its declared result.

# Invariants

Pass expected owner references and data minimization constraints explicitly, not raw credentials or unrestricted records.

Historic evidence does not carry present authorization; enforce the current caller and scope on resume.

Reconciliation rule: Evidence context preserves required reference categories and available observations independently.

# Integration

```text
authenticated caller, approved policy and adapter cut
   ↓
rust/crates/kernel/ledger-services/src/context/evidence_context.rs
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

File-specific proposed acceptance (NotRun): Request lists source A and B with only A observed; output A observed and B unavailable.

[LS96-06 acceptance](../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, restart under the same historical cut after caller access changes and prove no records are disclosed under invalid scope. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `evidence_context.rs`. Tested by `source_a_observed_and_b_unavailable`. The ledger kernel's own types are reused rather than made again.
