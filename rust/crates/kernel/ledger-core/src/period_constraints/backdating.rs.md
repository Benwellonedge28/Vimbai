# src/period_constraints/backdating.rs

## As built, 2027-01-01

A backdated entry keeps both dates: the past day it takes effect and the real time it was recorded. It is allowed only under a policy that permits it, and the policy is recorded with it.

| Rule | Where it is tested |
| --- | --- |
| A backdated entry needs a policy and keeps both dates | `a_backdated_entry_needs_a_policy_and_keeps_both_dates` in this file |

## The design

<!-- Backdating owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `period_constraints/backdating` contract for commit-time period guard. The pinned owner design declares `src/period_constraints/backdating.rs` at line 919.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Keep real recording time independent from past effective date, retaining evidence of applicable policy. Posting and closure must share qualified observed version and permitted ordering.

# Integration

~~~text
recorded fiscal state, calendar and effective transaction date
   ↓
Backdating owner evidence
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
