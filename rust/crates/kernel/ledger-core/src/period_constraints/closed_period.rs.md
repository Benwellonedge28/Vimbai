# src/period_constraints/closed_period.rs

## As built, 2027-01-01

A closed period takes no ordinary entry. The refusal says what would be needed, an adjustment or a reopening, and the entry's date is never moved to the next open period to get it through.

| Rule | Where it is tested |
| --- | --- |
| An entry into a closed month keeps its date and is told what it needs | `an_entry_into_a_closed_month_keeps_its_date_and_is_told_what_it_needs` in this file |

## The design

<!-- Closed Period owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `period_constraints/closed_period` contract for commit-time period guard. The pinned owner design declares `src/period_constraints/closed_period.rs` at line 917.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Refuse normal posting into closed period; report correction/reopen requirements rather than auto-shifting dates. Posting and closure must share qualified observed version and permitted ordering.

# Integration

~~~text
recorded fiscal state, calendar and effective transaction date
   ↓
Closed Period owner evidence
   ↓
commit-time period guard
~~~

# Scalability

No semantic limit is imposed on eligible scoped period constraints work. Recheck under the same commit guard; validation does not reserve access to the period. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Recheck under the same commit guard; validation does not reserve access to the period. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for ClosedPeriod, StaleState, MissingReopenEvidence. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with PeriodRef, CalendarEdition, StateVersion, EffectiveDate, DecisionRef. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** Given: Posting is validated at period version 8. Close commits version 9 before the posting reaches the compare-and-set boundary. Expected: Reject stale posting; do not move it to another period automatically. In the opposite ordering, closing uses the new committed cut. At this module, retain separate scoped records from before and after an unavailable required observation; preserve the previously qualified value and make local coverage visibly incomplete.
