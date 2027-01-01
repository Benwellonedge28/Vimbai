# src/journal/immutable_payload.rs

## As built, 2027-01-01

The figures of a committed entry as they were committed. A later correction is shown beside it as its own entry; the original's figures never change to show the corrected amount.

| Rule | Where it is tested |
| --- | --- |
| The original shows ten and the correction shows two beside it | `the_original_shows_ten_and_the_correction_shows_two_beside_it` in this file |

## The design

# Ownership

This file owns the Ledger Core `journal/immutable_payload` contract for posting intent or readback verifier. Its source destination, `rust/crates/kernel/ledger-core/src/journal/immutable_payload.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 585; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Preserve canonical financial fields after commit and express corrections as new statements.

Exact immutable lines and complete membership remain associated across original and correction editions.

Reconciliation rule: Read-side payload history preserves original financial record fields and subsequent correction references as separate records.

# Integration

```text
scope-bound journal and owner-visible source editions
   ↓
rust/crates/kernel/ledger-core/src/journal/immutable_payload.rs
   ↓
posting intent or readback verifier
```

Logical typed contract: JournalId, LineId, Scope, EffectKind, RecordedCut. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped journal work. Check canonical membership in stable order with bounded state and refuse incomplete authoritative output. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Check canonical membership in stable order with bounded state and refuse incomplete authoritative output. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for MissingLine, WrongScope, InvalidLink. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with JournalId, LineId, Scope, EffectKind, RecordedCut. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

## lc100-journal-immutable-payload

New local acceptance (NotRun): Synthetic original record J1 has amount 10, correction C1 references J1 and amount 2; display J1 original 10 and distinct C1 2.

Historical reference LC98-03 below is unresolved in the exact pinned master or missing linked suite; it is retained as historical context, not recovered execution or case evidence.

LC98-03 acceptance (historical unresolved reference) (NotRun). In this module, remove one required line or change reversal multiplicity while holding group totals constant. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
