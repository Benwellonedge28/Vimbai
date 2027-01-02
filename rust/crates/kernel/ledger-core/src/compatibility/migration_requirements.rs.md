# src/compatibility/migration_requirements.rs

## As built, 2027-01-01

Before an old path is replaced, each effect it made is mapped to the new path's effect, in the same Book, and the two are shown to behave the same on recorded cases. Until every case passes, the old path stays.

| Rule | Where it is tested |
| --- | --- |
| One unmapped effect or failed case keeps the old path | `one_unmapped_effect_or_failed_case_keeps_the_old_path` in this file |

## The design

<!-- Ledger Core migration requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `compatibility/migration_requirements` contract for existing adapter caller. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/compatibility/migration_requirements.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Record scoped effect identity mappings, scope boundaries and exact source behavior tests before enabling replacement. Legacy response is retained but cannot supply newer authoritative grade on its own.

# Integration

~~~text
legacy immutable records and pinned mapping policy
   ↓
Ledger Core migration requirements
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
