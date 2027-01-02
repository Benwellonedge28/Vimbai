# tests/offline_contracts.rs

## As built, 2027-01-01

Offline work across the public face: pending work restored under a device whose authority has moved on is not posted and does not become a writer, and positions in different streams never compare.

| Rule | Where it is tested |
| --- | --- |
| Restored pending work under stale authority is not posted | `restored_pending_work_under_stale_authority_is_not_posted` in this file |
| Every stream position pair orders as the vectors say | `every_stream_position_pair_orders_as_the_vectors_say` in this file |

## The design

# Ownership

This file owns the Ledger Core `tests/offline_contracts` contract for implementation acceptance runner. Its implementation or test destination, `rust/crates/kernel/ledger-core/tests/offline_contracts.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1818](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1818).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Restore a pending offline entry under stale device authority and verify no writer activation and no automatic posting.

No test merits Pass unless it exercises the stated effect and its failure boundary under a declared backend or pure fixture.

**File-specific invariant:** Proposed record fixture isolates pending local observation, supplied historic-context reference and durable outcome pointer as distinct metadata without reconnecting or activating a writer.

# Integration

```text
deterministic feature fixtures and adapter readback harness
   ↓
rust/crates/kernel/ledger-core/tests/offline_contracts.rs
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

**File-specific proposed acceptance (NotRun):** Given mock offline record marked pending with historical context descriptor and no owner receipt, assert read model reports provisional status, leaves serving metadata unchanged and performs no replay.

Original acceptance trace: `LC99-13`. This is design qualification only; execution and owner acceptance remain NotRun.
