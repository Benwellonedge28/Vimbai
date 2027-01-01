# src/persistence_contracts/immutable_record.rs

## As built, 2027-01-01

A stored record keeps its original fields for ever. An amendment is stored beside it and linked; reading the record shows both, the original unchanged.

| Rule | Where it is tested |
| --- | --- |
| An amendment is linked and the original category stays | `an_amendment_is_linked_and_the_original_category_stays` in this file |

## The design

# Ownership

This file owns the Ledger Core `persistence_contracts/immutable_record` contract for history, recovery and receipt verifier. Its source destination, `rust/crates/kernel/ledger-core/src/persistence_contracts/immutable_record.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 1278; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Require stored original financial fields and links survive correction without mutation.

A durable qualifier requires independent readback and actual backend evidence.

Reconciliation rule: An immutable-source read view retains original record values and separately recorded amendment references.

# Integration

```text
complete validated effect set and durable adapter observations
   ↓
rust/crates/kernel/ledger-core/src/persistence_contracts/immutable_record.rs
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

## lc100-persistence-contracts-immutable-record

New local acceptance (NotRun): A source record A originally names category K and a later amendment describes K2; show A original K and linked amendment K2 separately.

Historical reference LC98-10 below is unresolved in the exact pinned master or missing linked suite; it is retained as historical context, not recovered execution or case evidence.

LC98-10 acceptance (historical unresolved reference) (NotRun). In this module, kill the writer after a staged write and validate backend state after reopening before claiming commit. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
