# src/period_constraints/concurrent_closure.rs

## As built, 2027-01-01

A close and a posting racing for one period. Whichever commits first wins: a posting checked against an open period it read is refused if the close committed before it; a close that commits after the posting covers it. Order comes from the editions, never from clock readings.

| Rule | Where it is tested |
| --- | --- |
| A posting prepared before a close committed is stopped | `a_posting_prepared_before_a_close_committed_is_stopped` in this file |

## The design

# Ownership

This file owns the Ledger Core `period_constraints/concurrent_closure` contract for commit-time period guard. Its source destination, `rust/crates/kernel/ledger-core/src/period_constraints/concurrent_closure.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:922](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L922).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

If close wins the state transition before posting commits, stale posting stops; if posting wins, close evaluates new cut.

Posting and closure must share qualified observed version and permitted ordering.

**File-specific invariant:** Period-close order observation retains original period version and independently supplied closure or posting outcome records, rather than inferring actual order from timestamp display.

# Integration

```text
recorded fiscal state, calendar and effective transaction date
   ↓
rust/crates/kernel/ledger-core/src/period_constraints/concurrent_closure.rs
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

**File-specific proposed acceptance (NotRun):** Mock closing and posting observations share display time but cite different period versions. Catalogue distinguishes them and does not promote stale preparation to accepted effect.

Original acceptance trace: `LC98-07`. This is design qualification only; execution and owner acceptance remain NotRun.
