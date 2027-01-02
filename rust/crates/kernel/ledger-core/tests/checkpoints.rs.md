# tests/checkpoints.rs

## As built, 2027-01-01

Checkpoints across the public face: a history with its last entry missing is caught, a checkpoint from another Book is refused, and equal totals in two Books are not the same total.

| Rule | Where it is tested |
| --- | --- |
| A shortened history and another books checkpoint are caught | `a_shortened_history_and_another_books_checkpoint_are_caught` in this file |
| Equal totals in two books are not the same total | `equal_totals_in_two_books_are_not_the_same_total` in this file |

## The design

# Ownership

This file owns the Ledger Core `tests/checkpoints` contract for implementation acceptance runner. Its implementation or test destination, `rust/crates/kernel/ledger-core/tests/checkpoints.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1813](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1813).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Reject equal numeric positions from mismatched authority epochs and check reported coverage misses a known segment.

No test merits Pass unless it exercises the stated effect and its failure boundary under a declared backend or pure fixture.

**File-specific invariant:** Proposed fixture checks declared coverage and independently supplied checkpoint metadata, not simply count or label.

# Integration

```text
deterministic feature fixtures and adapter readback harness
   ↓
rust/crates/kernel/ledger-core/tests/checkpoints.rs
   ↓
implementation acceptance runner
```

Logical typed contract: FixtureId, ExactInput, ExpectedResult, ObservedResult, BackendGrade. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped tests work. Keep fixture/resource use explicit and fully isolated; skip claims for tests that could not run. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Keep fixture/resource use explicit and fully isolated; skip claims for tests that could not run. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for AssertionFailed, FixtureInvalid, BackendUnavailable. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with FixtureId, ExactInput, ExpectedResult, ObservedResult, BackendGrade. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

[LC99-13 acceptance](../LEDGER-DESIGN.md) (NotRun). In this module, run the listed positive/negative invariant and compare actual coverage and durable effects with the declared oracle. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

**File-specific proposed acceptance (NotRun):** Two synthetic checkpoint descriptors share count but one has a missing member reference; assert complete versus incomplete coverage and no activation.

Original acceptance trace: `LC99-13`. This is design qualification only; execution and owner acceptance remain NotRun.
