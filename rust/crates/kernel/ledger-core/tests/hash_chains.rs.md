# tests/hash_chains.rs

## As built, 2027-01-01

Chains across the public face: a segment verified after a trusted point is verified only for that segment, and does not stand for the whole history.

| Rule | Where it is tested |
| --- | --- |
| A verified segment is not a verified history | `a_verified_segment_is_not_a_verified_history` in this file |

## The design

# Ownership

This file owns the Ledger Core `tests/hash_chains` contract for implementation acceptance runner. Its implementation or test destination, `rust/crates/kernel/ledger-core/tests/hash_chains.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1811](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1811).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Use existing approved verifier and fixture versions; compare an authorized verified segment with a complete-history claim and require separate coverage.

No test merits Pass unless it exercises the stated effect and its failure boundary under a declared backend or pure fixture.

**File-specific invariant:** Proposed isolated fixture verifies supplied historical verification observations remain scoped to declared segment and do not establish full financial-history coverage. No cryptographic techniques or actual verifier run are specified.

# Integration

```text
deterministic feature fixtures and adapter readback harness
   ↓
rust/crates/kernel/ledger-core/tests/hash_chains.rs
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

**File-specific proposed acceptance (NotRun):** Given mock evidence record for segment S1 and a distinct full-history coverage descriptor missing S2, assert the reader reports limited coverage despite supplied match label. No live data or cryptographic processing.

Original acceptance trace: `LC99-13`. This is design qualification only; execution and owner acceptance remain NotRun.
