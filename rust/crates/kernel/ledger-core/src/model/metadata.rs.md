# src/model/metadata.rs

## As built, 2027-01-01

Which facts of an entry are committed, by format. Facts outside the list, such as a colour or a note's layout, can change without changing what the entry means; facts on it never can.

| Rule | Where it is tested |
| --- | --- |
| The committed facts are the format one entry fields and nothing else | `the_committed_facts_are_the_format_one_entry_fields_and_nothing_else` in this file |

## The design

<!-- Ledger Core metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `model/metadata` contract for posting and verification predicates. Its source destination, `rust/crates/kernel/ledger-core/src/model/metadata.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Whitelist commitment-relevant metadata fields by version; mutable presentation cannot change historic financial meaning. Draft, committed edition and correction are distinct typed states or references.

# Integration

~~~text
immutable typed Book, chart and journal inputs
   ↓
Ledger Core metadata
   ↓
posting and verification predicates
~~~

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

**Proposed; NotRun.** LC98-01 acceptance (NotRun). In this module, change the exact version or scope while leaving the name or scalar untouched. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes. Named owner fixture LC98-01: Given: Two Books use display account code 1000 and the same external transaction reference, but the durable IDs and owners differ. Expected: Reject the wrong-scope reference. Trace alias and receipt ID must not substitute for original operation identity.
