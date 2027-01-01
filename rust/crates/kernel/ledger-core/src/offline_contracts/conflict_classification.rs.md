# src/offline_contracts/conflict_classification.rs

## As built, 2027-01-01

Work from a device that meets other work on reconnecting is sorted: a retry of what the server has, a change made to an older edition, or a different intent for the same thing. The last one written never simply wins.

| Rule | Where it is tested |
| --- | --- |
| A change to an older edition is stale not the winner | `a_change_to_an_older_edition_is_stale_not_the_winner` in this file |

## The design

<!-- Conflict Classification owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `offline_contracts/conflict_classification` contract for offline reconciliation adapter. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/offline_contracts/conflict_classification.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit. The pinned owner design declares `src/offline_contracts/conflict_classification.rs` at line 1383.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Distinguish equivalent retry, stale version and competing intents without last-write-wins for financial effects. Transport accepted and local deliverability do not prove durable posting.

# Integration

~~~text
device-local facts and independently issued current owner results
   ↓
Conflict Classification owner evidence
   ↓
offline reconciliation adapter
~~~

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

**Proposed; NotRun.** Given: An offline record is restored onto a replacement device and its earlier upload had a transport acknowledgement; prior device authority is stale. Expected: Preserve the original pending intent with no authoritative posting or writer authority; re-evaluate current rights before remote access. At this module, retain separate scoped records from before and after an unavailable required observation; preserve the previously qualified value and make local coverage visibly incomplete.
