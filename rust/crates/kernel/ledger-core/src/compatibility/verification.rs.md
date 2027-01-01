# src/compatibility/verification.rs

## As built, 2027-01-01

The old paths are checked against their own recorded outputs, apart from the new rules. An old path that still gives its recorded answer is compatible; that says nothing about whether the answer meets the new rules.

| Rule | Where it is tested |
| --- | --- |
| A changed old answer is named | `a_changed_old_answer_is_named` in this file |

## The design

<!-- Ledger Core verification; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `compatibility/verification` contract for existing adapter caller. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/compatibility/verification.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Replay golden legacy outputs independently from new protected assurance criteria. Legacy response is retained but cannot supply newer authoritative grade on its own.

# Integration

~~~text
legacy immutable records and pinned mapping policy
   ↓
Ledger Core verification
   ↓
existing adapter caller
~~~

# Scalability

No semantic limit is imposed on eligible scoped compatibility work. Bound translating work and preserve original payload only as authorized. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Bound translating work and preserve original payload only as authorized. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnsupportedVersion, LossOfPrecision, UnqualifiedResult. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with LegacyVersion, RawMeaning, QualifiedMapping, Grade. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** LC99-11 acceptance (NotRun). In this module, compare golden legacy results with a stronger request requiring unavailable owner proof. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes. Named owner fixture LC99-11: Given: Legacy analytics returns equal sides for a set of caller-provided entry amounts, while independently supplied canonical lines disagree. Expected: Maintain the legacy response for compatibility only. Qualified Core exact view rejects imbalance and is not overwritten by a convenience calculation.
