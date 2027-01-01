# src/period_constraints/verification.rs

## As built, 2027-01-01

At commit the period is read again. An open period seen when the entry was prepared does not prove it is open now: the period read back must be the same edition and still open.

| Rule | Where it is tested |
| --- | --- |
| A period closed since the entry was prepared stops it | `a_period_closed_since_the_entry_was_prepared_stops_it` in this file |

## The design

# Ownership

This file owns the Ledger Core `period_constraints/verification` contract for commit-time period guard. Its source destination, `rust/crates/kernel/ledger-core/src/period_constraints/verification.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:923](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L923).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Verify the actual effective period/version at commit; an earlier open snapshot cannot prove eligibility now.

Posting and closure must share qualified observed version and permitted ordering.

**File-specific invariant:** Period verification descriptor binds supplied effective period revision and independent readback decision, not prior open-status label.

# Integration

```text
recorded fiscal state, calendar and effective transaction date
   ↓
rust/crates/kernel/ledger-core/src/period_constraints/verification.rs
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

[LC98-07 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, interleave validation, close, and posting on one period version and verify only allowed durable ordering. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

**File-specific proposed acceptance (NotRun):** Mock preparation references period P1 while readback indicates P2; report mismatch and preserve prior record without changing period or posting.

Original acceptance trace: `LC98-07`. This is design qualification only; execution and owner acceptance remain NotRun.
