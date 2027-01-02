# tests/security_contracts.rs

## As built, 2027-01-01

Defences across the public face: an approval for an earlier edition does not approve the current one, and every adversarial amount text is refused.

| Rule | Where it is tested |
| --- | --- |
| An expired approval does not approve the current edition | `an_expired_approval_does_not_approve_the_current_edition` in this file |
| Every adversarial amount is refused | `every_adversarial_amount_is_refused` in this file |

## The design

# Ownership

This file owns the Ledger Core `tests/security_contracts` contract for implementation acceptance runner. Its implementation or test destination, `rust/crates/kernel/ledger-core/tests/security_contracts.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1819](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1819).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Check current scope and exact operation edition with an expired approval and ensure refused access plus safe diagnostics.

No test merits Pass unless it exercises the stated effect and its failure boundary under a declared backend or pure fixture.

**File-specific invariant:** Proposed defensive metadata fixture asserts supplied review references remain exact to operation edition and missing/current-mismatched evidence never becomes qualification. No access mechanism, real accounts or live authorization tested here.

# Integration

```text
deterministic feature fixtures and adapter readback harness
   ↓
rust/crates/kernel/ledger-core/tests/security_contracts.rs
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

**File-specific proposed acceptance (NotRun):** Given synthetic request edition E2 and supplied historical review pointer for E1, assert reader retains original pointer and reports unqualified current metadata, with no permission or journal effect.

Original acceptance trace: `LC99-13`. This is design qualification only; execution and owner acceptance remain NotRun.
