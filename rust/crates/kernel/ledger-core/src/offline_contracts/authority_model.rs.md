# src/offline_contracts/authority_model.rs

## As built, 2027-01-01

Three things about work done offline are kept apart: the device was allowed to record it, the server agrees now, and the server committed it. Only the last makes it part of the ledger.

| Rule | Where it is tested |
| --- | --- |
| Permission to record offline is not a commit | `permission_to_record_offline_is_not_a_commit` in this file |

## The design

# Ownership

This file owns the Ledger Core `offline_contracts/authority_model` contract for offline reconciliation adapter. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/offline_contracts/authority_model.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1373](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1373).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Separate offline operation permission, present remote decision and authoritative commit evidence.

Transport accepted and local deliverability do not prove durable posting.

**File-specific invariant:** Offline authority metadata distinguishes historical context, supplied present review reference and durable outcome evidence by exact original operation identity; never issues authority.

# Integration

```text
device-local facts and independently issued current owner results
   ↓
rust/crates/kernel/ledger-core/src/offline_contracts/authority_model.rs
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

**File-specific proposed acceptance (NotRun):** Two mock offline observations cite same operation label, different revisions and one historic decision pointer. Reader preserves both and marks current outcome unknown without reconnecting.

Original acceptance trace: `LC99-04`. This is design qualification only; execution and owner acceptance remain NotRun.
