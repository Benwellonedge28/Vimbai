# src/temporal/historical_rate.rs

## As built, 2027-01-01

Verifying a past conversion uses the rate recorded for that day as known then. Today's quote is never used to check an old entry.

| Rule | Where it is tested |
| --- | --- |
| An old entry is checked at its own days rate not todays | `an_old_entry_is_checked_at_its_own_days_rate_not_todays` in this file |

## The design

<!-- Ledger Core historical rate; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `temporal/historical_rate` contract for authorized historical verifier. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/temporal/historical_rate.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Bind rate owner edition, observation and effective applies-to window; never inject current quotes into historical verification. Business-effective date and time of recording remain independent.

# Integration

~~~text
recorded cuts, effective dates and historical policy facts
   ↓
Ledger Core historical rate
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
