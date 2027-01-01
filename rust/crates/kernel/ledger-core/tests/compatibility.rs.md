# tests/compatibility.rs

## As built, 2027-01-01

Old histories across the public face: every entry stamped before format 1, in the historical vectors worked out separately, still gets exactly its old stamp, linked to the one before.

| Rule | Where it is tested |
| --- | --- |
| Every old stamp is reproduced exactly | `every_old_stamp_is_reproduced_exactly` in this file |

## The design

# Ownership

This file owns the Ledger Core `tests/compatibility` contract for implementation acceptance runner. Its implementation or test destination, `rust/crates/kernel/ledger-core/tests/compatibility.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../LEDGER-DESIGN.md) at source line 1825; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Run golden legacy read shapes against preserved fixture versions and assert new qualified path refuses unavailable owner proof.

No test merits Pass unless it exercises the stated effect and its failure boundary under a declared backend or pure fixture.

Reconciliation rule: Test preserved versioned read shape independently of current evidence availability.

# Integration

```text
deterministic feature fixtures and adapter readback harness
   ↓
rust/crates/kernel/ledger-core/tests/compatibility.rs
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

## lc99-13-local-tests-compatibility-rs

New local acceptance (NotRun): Decode an old-format synthetic value under declared compatible version, compare original field shape, and ensure missing evidence stays unavailable.

Historical reference LC99-13 below is unresolved in the exact pinned master; it is retained as historical context, not recovered execution or case evidence.

LC99-13 acceptance (historical unresolved reference) (NotRun). In this module, run the listed positive/negative invariant and compare actual coverage and durable effects with the declared oracle. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
