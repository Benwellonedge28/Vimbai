# src/offline_contracts/mod.rs

## As built, 2027-01-01

Work done while cut off from the server: provisional until the server accepts it. Sending and syncing are not here.

## The design

# Ownership

This file owns the Ledger Core `offline_contracts/mod` contract for offline reconciliation adapter. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/offline_contracts/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1372](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1372).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose constraints for provisional work and verified adoption, not local or remote sync execution.

Transport accepted and local deliverability do not prove durable posting.

**File-specific invariant:** Offline contract facade exposes local provisional input, original operation, supplied context and independently supplied owner outcome metadata without actual sync, authorization or posting. Exact local direct child records: authority_model.rs, local_ledger_identity.rs, replica_identity.rs, device_reference.rs, delegated_authority_evidence.rs, local_sequence.rs, provisional_effect.rs, authoritative_effect.rs, origin_binding.rs, duplicate_equivalence.rs, conflict_classification.rs, history_segment.rs, reconciliation_evidence.rs, rejection_evidence.rs, recovery_evidence.rs, verification.rs. Direct owner-local child contracts: `authoritative_effect.rs.md`, `authority_model.rs.md`, `conflict_classification.rs.md`, `delegated_authority_evidence.rs.md`, `device_reference.rs.md`, `duplicate_equivalence.rs.md`, `history_segment.rs.md`, `local_ledger_identity.rs.md`, `local_sequence.rs.md`, `origin_binding.rs.md`, `provisional_effect.rs.md`, `reconciliation_evidence.rs.md`, `recovery_evidence.rs.md`, `rejection_evidence.rs.md`, `replica_identity.rs.md`, `verification.rs.md`.

# Integration

```text
device-local facts and independently issued current owner results
   ↓
rust/crates/kernel/ledger-core/src/offline_contracts/mod.rs
   ↓
offline reconciliation adapter
```

Logical typed contract: DeviceGeneration, OriginalOperation, LocalCut, DurableOutcome. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped offline contracts work. Keep local provisional suffix distinct and preserve original identities across retry/recovery. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Keep local provisional suffix distinct and preserve original identities across retry/recovery. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for RevokedScope, UnknownCommit, ChangedIntent. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with DeviceGeneration, OriginalOperation, LocalCut, DurableOutcome. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

[LC99-04 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, restore unsynced work on a replacement device with stale authority and no matching receipt. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

**File-specific proposed acceptance (NotRun):** Two synthetic offline record descriptors share label and value but one only has local receipt and other independently supplied owner outcome reference. Reader retains distinct status and performs no live action.

Original acceptance trace: `LC99-04`. This is design qualification only; execution and owner acceptance remain NotRun.
