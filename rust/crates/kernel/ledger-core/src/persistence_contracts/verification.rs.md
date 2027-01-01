# src/persistence_contracts/verification.rs

## As built, 2027-01-01

After an interrupted write, the store is read again. If the entry and the operation's result are both there, it committed; if neither is, it did not; if only one is, or the read could not be made, the outcome stays unknown.

| Rule | Where it is tested |
| --- | --- |
| Half a write or no read leaves the outcome unknown | `half_a_write_or_no_read_leaves_the_outcome_unknown` in this file |

## The design

# Ownership

This file owns the Ledger Core `persistence_contracts/verification` contract for history, recovery and receipt verifier. Its source destination, `rust/crates/kernel/ledger-core/src/persistence_contracts/verification.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1291](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1291).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Reopen and read exact committed objects and operation mapping after interruption; if evidence is missing remain Unknown.

A durable qualifier requires independent readback and actual backend evidence.

**File-specific invariant:** Verification record reports independently supplied readback and operation mapping evidence; when member coverage is missing, committed claim remains unknown.

# Integration

```text
complete validated effect set and durable adapter observations
   ↓
rust/crates/kernel/ledger-core/src/persistence_contracts/verification.rs
   ↓
history, recovery and receipt verifier
```

Logical typed contract: EffectSet, SourceCut, PersistedSequence, AdapterReceipt, Grade. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped persistence contracts work. Keep owner persistence transactional and acquired resources bounded; no implicit promotion on interruption. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Keep owner persistence transactional and acquired resources bounded; no implicit promotion on interruption. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for Unavailable, MissingHistory, UnsupportedDurability. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with EffectSet, SourceCut, PersistedSequence, AdapterReceipt, Grade. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

[LC98-10 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, kill the writer after a staged write and validate backend state after reopening before claiming commit. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

**File-specific proposed acceptance (NotRun):** Mock restore-verification descriptor has member A but missing member B from declared receipt; mark incomplete coverage, no retry or rollback inference.

Original acceptance trace: `LC98-10`. This is design qualification only; execution and owner acceptance remain NotRun.
