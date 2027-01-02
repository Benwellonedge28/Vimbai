# src/period_constraints/reopening_evidence.rs

## As built, 2027-01-01

Reopening a closed period needs a decision granted elsewhere, for that period at its edition and for the operation asked. The kernel checks the decision fits; it never grants one.

| Rule | Where it is tested |
| --- | --- |
| A decision for another edition of the period does not reopen it | `a_decision_for_another_edition_of_the_period_does_not_reopen_it` in this file |

## The design

<!-- Reopening Evidence owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `period_constraints/reopening_evidence` contract for commit-time period guard. The pinned owner design declares `src/period_constraints/reopening_evidence.rs` at line 920.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Bind independently granted reopen decision, exact period edition and authorized operation, without granting it. Posting and closure must share qualified observed version and permitted ordering.

# Integration

~~~text
recorded fiscal state, calendar and effective transaction date
   ↓
Reopening Evidence owner evidence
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
