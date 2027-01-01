# Ownership

This file owns the Ledger Services `recovery_verification/restored_accounts` contract for authorized recovery owner. Its source destination, `rust/crates/kernel/ledger-services/src/recovery_verification/restored_accounts.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 963; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Compare stable source account IDs and edition mapping; preserve closed and inactive records in historical reads.

A verified restore is distinct from granted activation; never repair production as part of verification.

Reconciliation rule: Account comparison preserves source and restored identities including historical closed status metadata.

# Integration

```text
staged restore and independently read source
   ↓
rust/crates/kernel/ledger-services/src/recovery_verification/restored_accounts.rs
   ↓
authorized recovery owner
```

Logical typed contract: RecoveryId, SourceCut, StagedGeneration, Mapping, ActivationEvidence. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped recovery verification work. Compare scoped ranges incrementally and preserve the previous active generation on error. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Compare scoped ranges incrementally and preserve the previous active generation on error. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for MissingRecord, Divergence, UnapprovedActivation. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with RecoveryId, SourceCut, StagedGeneration, Mapping, ActivationEvidence. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

Historical named case `LS97-02` (NotRun), exact verified Candidate 100 owner master line 12328; [owner master](../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): Source A closed at E1 but restored observation labels A active; report state-edition mismatch.

[LS97-02 acceptance](../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, restore equal counts with a changed endpoint, then retry an interrupted operation under the original ID. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `restored_accounts.rs`. The ledger kernel's own types are reused rather than made again.
