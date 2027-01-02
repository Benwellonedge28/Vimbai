# src/transaction/transition_constraints.rs

## As built, 2027-01-01

How an outcome may change. An unknown outcome becomes failed only when the store confirms nothing was applied; it is never marked failed just because no receipt came, and it is never sent again under a new identity.

| Rule | Where it is tested |
| --- | --- |
| A missing receipt alone never settles an unknown outcome | `a_missing_receipt_alone_never_settles_an_unknown_outcome` in this file |

## The design

# Ownership

This file owns the Ledger Core `transaction/transition_constraints` contract for durable outcome resolver. Its source destination, `rust/crates/kernel/ledger-core/src/transaction/transition_constraints.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:703](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L703).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Refuse a transition from Unknown to Failed without owner confirmation; no auto-resubmission with new identity.

Same original input can retry; a different effect set under the same operation cannot.

**File-specific invariant:** Transition record distinguishes unknown observation and owner-confirmed failed outcome, never promoting absent receipt to definite rollback.

# Integration

```text
immutable original intent and effect/attempt records
   ↓
rust/crates/kernel/ledger-core/src/transaction/transition_constraints.rs
   ↓
durable outcome resolver
```

Logical typed contract: OperationId, AttemptId, RequestEdition, EffectSet, Outcome. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped transaction work. Separate attempt metadata from the durable mapping and preserve unconfirmed outcomes. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Separate attempt metadata from the durable mapping and preserve unconfirmed outcomes. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for IdentityConflict, IncompleteReceipt, UnknownCommit. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with OperationId, AttemptId, RequestEdition, EffectSet, Outcome. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

[LC98-04 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, retry same input, then changed input, and verify exactly one committed effect set. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

**File-specific proposed acceptance (NotRun):** Two fictional operation records have missing reply; one contains supplied no-effect evidence and one does not. Reader differentiates confirmed failure and unknown.

Original acceptance trace: `LC98-04`. This is design qualification only; execution and owner acceptance remain NotRun.
