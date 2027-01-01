# src/temporal/verification.rs

## As built, 2027-01-01

The two views of a history kept apart: what was known at a point in the record, and what is now known about a day. A restatement changes the second and never the first.

| Rule | Where it is tested |
| --- | --- |
| A later restatement leaves what was known then unchanged | `a_later_restatement_leaves_what_was_known_then_unchanged` in this file |

## The design

<!-- Ledger Core verification; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `temporal/verification` contract for authorized historical verifier. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/temporal/verification.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Reproduce distinct as-known and restated views and verify underlying effective/recorded relations separately. Business-effective date and time of recording remain independent.

# Integration

~~~text
recorded cuts, effective dates and historical policy facts
   ↓
Ledger Core verification
   ↓
authorized historical verifier
~~~

# Scalability

No semantic limit is imposed on eligible scoped temporal work. Read historical versions incrementally while maintaining one intended recorded cut. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Read historical versions incrementally while maintaining one intended recorded cut. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for MixedCut, UnknownCalendar, UnqualifiedHistory. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with BusinessDate, RecordingCut, PolicyEdition, EffectiveInterval. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** LC99-02 acceptance (NotRun). In this module, compare an original as-known view and an explicitly later qualified effective view. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes. Named owner fixture LC99-02: Given: A correction effective February 28 is recorded March 5. A query asks for February 28 as known then, followed by February effective with a March cut. Expected: First retains original facts; qualifying March-cut view includes the linked correction without rewriting earlier provenance.
