# src/concurrency_contracts/concurrent_reversal.rs

## As built, 2027-01-01

Two reversals of one entry sent at once: the store accepts the first it commits and refuses the other. The kernel names the rule; only the store can decide which came first.

| Rule | Where it is tested |
| --- | --- |
| The second of two racing reversals is refused and a repeat of the first is the same | `the_second_of_two_racing_reversals_is_refused_and_a_repeat_of_the_first_is_the_same` in this file |

## The design

# Ownership

This file owns the Ledger Core `concurrency_contracts/concurrent_reversal` contract for atomic posting or reversal executor. Its source destination, `rust/crates/kernel/ledger-core/src/concurrency_contracts/concurrent_reversal.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1228](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1228).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Let adapter enforce uniqueness or authorized partial cumulative limit under simultaneous competing requests.

Pure validation describes the required concurrent behavior; adapters actually enforce it.

**File-specific invariant:** Pure reversal isolation contract retains original effect identity and accepted outcome evidence independently; only an adapter can establish the actual durable ordering.

# Integration

```text
expected owner state and adapter transaction evidence
   ↓
rust/crates/kernel/ledger-core/src/concurrency_contracts/concurrent_reversal.rs
   ↓
atomic posting or reversal executor
```

Logical typed contract: ExpectedState, AuthorityFence, ReadDependencies, AppliedEffect. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped concurrency contracts work. Use bounded immutable preparation and native owner execution without concurrent silent overwrite. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Use bounded immutable preparation and native owner execution without concurrent silent overwrite. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for StaleState, FenceMismatch, Conflict. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with ExpectedState, AuthorityFence, ReadDependencies, AppliedEffect. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

[LC98-09 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, race two consumers of a one-time effect and re-read actual durable results. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

**File-specific proposed acceptance (NotRun):** Mock two reversal outcome descriptors E1 and E2 refer to the same original immutable effect; one carries supplied accepted receipt, other conflict, with original record unchanged. Catalogue reports distinct observed outcomes without submitting reversals.

Original acceptance trace: `LC98-09`. This is design qualification only; execution and owner acceptance remain NotRun.
