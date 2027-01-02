# tests/transaction_identity.rs

## As built, 2027-01-01

Identities across the public face: an attempt id is not an operation id even when the two read the same, and reusing an operation id with changed content is refused.

| Rule | Where it is tested |
| --- | --- |
| An attempt id never stands for an operation | `an_attempt_id_never_stands_for_an_operation` in this file |

## The design

# Ownership

This file owns the Ledger Core `tests/transaction_identity` contract for implementation acceptance runner. Its implementation or test destination, `rust/crates/kernel/ledger-core/tests/transaction_identity.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../LEDGER-DESIGN.md) at source line 1800; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Separate scoped operation ID and attempt ID; reject reusing original ID with a changed payload.

No test merits Pass unless it exercises the stated effect and its failure boundary under a declared backend or pure fixture.

Reconciliation rule: Record-index fixture retains original and attempt reference types separately when printable strings coincide.

# Integration

```text
deterministic feature fixtures and adapter readback harness
   ↓
rust/crates/kernel/ledger-core/tests/transaction_identity.rs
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

Historical named case `LC99-13` (NotRun), exact verified owner master line 2517; [owner master](../LEDGER-DESIGN.md).

File-specific proposed acceptance (NotRun): A synthetic original operation X and observed attempt X have distinct type tags; round-trip keeps both.

[LC99-13 acceptance](../LEDGER-DESIGN.md) (NotRun). In this module, run the listed positive/negative invariant and compare actual coverage and durable effects with the declared oracle. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
