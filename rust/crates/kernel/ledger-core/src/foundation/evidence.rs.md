# foundation/evidence.rs

## As built, 2027-01-01

A reference to evidence another component holds: who owns it, which Book it is about, which edition of the thing it speaks to, and what it says is true. A reference is not the evidence; the kernel never makes one on its owner's behalf, and never takes one that speaks to another Book or another edition as though it spoke to this one.

| Rule | Where it is tested |
| --- | --- |
| Evidence about another book or another edition does not stand for this one | `evidence_about_another_book_or_another_edition_does_not_stand_for_this_one` in this file |

## The design

<!-- Evidence owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `foundation/evidence` contract for ledger validation entry point. The pinned owner design declares `src/foundation/evidence.rs` at line 353.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Bind evidence refs to owner, scope, target edition and asserted predicate; the kernel does not mint owner evidence. Scope namespaces and qualified evidence are never inferred from an identifier's printable form.

# Integration

~~~text
owner-issued scope, typed IDs and evidence editions
   ↓
Evidence owner evidence
   ↓
ledger validation entry point
~~~

# Scalability

No semantic limit is imposed on eligible scoped foundation work. Reject over-budget selections explicitly without losing required state. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Reject over-budget selections explicitly without losing required state. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for InvalidReference, UnsupportedVersion, EvidenceMissing. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with Scope, OperationId, EffectId, Version, EvidenceRef. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** Given: Two Books use display account code 1000 and the same external transaction reference, but the durable IDs and owners differ. Expected: Reject the wrong-scope reference. Trace alias and receipt ID must not substitute for original operation identity. At this module, retain separate scoped records from before and after an unavailable required observation; preserve the previously qualified value and make local coverage visibly incomplete.
