# src/period_constraints/calendar_reference.rs

## As built, 2027-01-01

The calendar a Book's periods follow, by name, edition and time zone. A historical period is read by the edition it names; if that edition is not available, the period is unresolved rather than read by the current one.

| Rule | Where it is tested |
| --- | --- |
| A period naming edition one is not read by edition two | `a_period_naming_edition_one_is_not_read_by_edition_two` in this file |

## The design

# Ownership

This file owns the Ledger Core `period_constraints/calendar_reference` contract for commit-time period guard. Its source destination, `rust/crates/kernel/ledger-core/src/period_constraints/calendar_reference.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 914; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Use registered calendar, timezone and authoritative boundary edition on every date calculation.

Posting and closure must share qualified observed version and permitted ordering.

Reconciliation rule: Calendar references retain applicable edition, not guessed timezone or current calendar name.

# Integration

```text
recorded fiscal state, calendar and effective transaction date
   ↓
rust/crates/kernel/ledger-core/src/period_constraints/calendar_reference.rs
   ↓
commit-time period guard
```

Logical typed contract: PeriodRef, CalendarEdition, StateVersion, EffectiveDate, DecisionRef. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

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

## lc100-period-constraints-calendar-reference

New local acceptance (NotRun): A historical period names Calendar C version 1, current registry lists v2; historical read preserves C v1 and unresolved v1 if unavailable.

Historical reference LC98-07 below is unresolved in the exact pinned master or missing linked suite; it is retained as historical context, not recovered execution or case evidence.

LC98-07 acceptance (historical unresolved reference) (NotRun). In this module, interleave validation, close, and posting on one period version and verify only allowed durable ordering. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
