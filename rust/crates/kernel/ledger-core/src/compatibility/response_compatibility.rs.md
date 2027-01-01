# src/compatibility/response_compatibility.rs

## As built, 2027-01-01

Old callers keep getting the answers they understand: the same codes for the same refusals. Where the old shape has no place for "unknown" or "not all evidence seen", the answer says so in its own field rather than pretending to be sure.

| Rule | Where it is tested |
| --- | --- |
| The old codes stay and uncertainty is labelled | `the_old_codes_stay_and_uncertainty_is_labelled` in this file |

## The design

<!-- Ledger Core response compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `compatibility/response_compatibility` contract for existing adapter caller. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/compatibility/response_compatibility.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Preserve stable type and historical error semantics while labeling missing evidence and unknown outcomes. Legacy response is retained but cannot supply newer authoritative grade on its own.

# Integration

~~~text
legacy immutable records and pinned mapping policy
   ↓
Ledger Core response compatibility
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
