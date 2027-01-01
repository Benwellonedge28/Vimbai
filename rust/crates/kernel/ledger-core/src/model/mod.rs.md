## As built, 2027-01-01

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares `entry` and `line`. The other model files are not built yet.

# Ownership

This file owns the Ledger Core `model/mod` contract for posting and verification predicates. Its source destination, `rust/crates/kernel/ledger-core/src/model/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 379; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose typed financial objects with no store, clock or network dependencies.

Draft, committed edition and correction are distinct typed states or references.

Reconciliation rule: Financial model vocabulary facade preserves declared reference role and observation type without representing an external action. Direct child contracts: `account_reference.rs`, `amount.rs`, `book_reference.rs`, `direction.rs`, `entry.rs`, `immutable_record.rs`, `journal_reference.rs`, `line.rs`, `metadata.rs`, `movement.rs`, `organisation_reference.rs`, `provenance.rs`, `quantity.rs`, `revision.rs`, `source_reference.rs`, `transaction_reference.rs`.

# Integration

```text
immutable typed Book, chart and journal inputs
   ↓
rust/crates/kernel/ledger-core/src/model/mod.rs
   ↓
posting and verification predicates
```

Logical typed contract: BookRef, ScopedAccount, JournalLine, EffectId, Revision. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped model work. Stream declared members without permitting partial authoritative totals. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Stream declared members without permitting partial authoritative totals. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for WrongScope, VersionConflict, MissingMember. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with BookRef, ScopedAccount, JournalLine, EffectId, Revision. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

Historical named case `LC98-01` (NotRun), exact verified owner master line 2521; [owner master](../../LEDGER-DESIGN.md).

File-specific proposed acceptance (NotRun): A source invoice reference and a journal reference both display X; their distinct typed roles and original IDs survive readback.

[LC98-01 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, change the exact version or scope while leaving the name or scalar untouched. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
