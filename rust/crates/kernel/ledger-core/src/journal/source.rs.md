# src/journal/source.rs

## As built, 2027-01-01

Where an entry came from: the source system, the record's id there and its revision. A message saying it was received is not the source's approval of it.

| Rule | Where it is tested |
| --- | --- |
| Being received is not being approved | `being_received_is_not_being_approved` in this file |

## The design

<!-- Ledger Core source; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `journal/source` contract for posting intent or readback verifier. Its source destination, `rust/crates/kernel/ledger-core/src/journal/source.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Require independent source namespace, original ID and revision; a transport acknowledgement is not source approval. Exact immutable lines and complete membership remain associated across original and correction editions.

# Integration

~~~text
scope-bound journal and owner-visible source editions
   ↓
Ledger Core source
   ↓
posting intent or readback verifier
~~~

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

**Proposed; NotRun.** LC98-03 acceptance (NotRun). In this module, remove one required line or change reversal multiplicity while holding group totals constant. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes. Named owner fixture LC98-03: Given: An original has two identical USD 25 debit lines for A and one USD 50 credit line for B. Proposed reversal uses one USD 50 credit in A instead of two USD 25 credits. Expected: Reject the line-multiplicity mismatch despite matching aggregate effects; leave original immutable.
