# src/persistence_contracts/durability_requirements.rs

## As built, 2027-01-01

What a store must promise before its receipt counts: the entry and all its lines written together and kept across a restart. A receipt from a store that does not promise both is not a durable receipt.

| Rule | Where it is tested |
| --- | --- |
| A store that may lose a write on restart gives no durable receipt | `a_store_that_may_lose_a_write_on_restart_gives_no_durable_receipt` in this file |

## The design

# Ownership

This file owns the Ledger Core `persistence_contracts/durability_requirements` contract for history, recovery and receipt verifier. Its source destination, `rust/crates/kernel/ledger-core/src/persistence_contracts/durability_requirements.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1281](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1281).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Define configured durability and failure-restart checks; acknowledgement alone cannot prove stable storage.

A durable qualifier requires independent readback and actual backend evidence.

**File-specific invariant:** Durability requirement records configured guarantee and actual independently supplied restart observation as separate fields.

# Integration

```text
complete validated effect set and durable adapter observations
   ↓
rust/crates/kernel/ledger-core/src/persistence_contracts/durability_requirements.rs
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

**File-specific proposed acceptance (NotRun):** Two mock storage reports show same acknowledgement status but only one supplies a restart evidence pointer; distinguish acknowledgement only and evidence-linked states.

Original acceptance trace: `LC98-10`. This is design qualification only; execution and owner acceptance remain NotRun.
