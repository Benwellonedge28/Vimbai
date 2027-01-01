# src/offline_contracts/provisional_effect.rs

## As built, 2027-01-01

What a device proposes while offline: the amount and currency it means to post. Until the server confirms it, what actually happened in the ledger is unknown, and it is shown that way.

| Rule | Where it is tested |
| --- | --- |
| Fifteen proposed is not fifteen posted | `fifteen_proposed_is_not_fifteen_posted` in this file |

## The design

# Ownership

This file owns the Ledger Core `offline_contracts/provisional_effect` contract for offline reconciliation adapter. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/offline_contracts/provisional_effect.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 1379; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Record draft and proposed financial intent without asserting accounting effect.

Transport accepted and local deliverability do not prove durable posting.

Reconciliation rule: A proposed effect descriptor does not constitute independently observed applied accounting effect.

# Integration

```text
device-local facts and independently issued current owner results
   ↓
rust/crates/kernel/ledger-core/src/offline_contracts/provisional_effect.rs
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

## lc100-offline-contracts-provisional-effect

New local acceptance (NotRun): A synthetic provisional record lists USD 15 and no confirmed posting receipt; display proposal USD 15 and actual effect unknown.

Historical reference LC99-04 below is unresolved in the exact pinned master or missing linked suite; it is retained as historical context, not recovered execution or case evidence.

LC99-04 acceptance (historical unresolved reference) (NotRun). In this module, restore unsynced work on a replacement device with stale authority and no matching receipt. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
