# src/security_contracts/replay_constraints.rs

## As built, 2027-01-01

A request sent again with the same operation and the same content is a retry of the first, not a second request. An old answer to it is not permission to send something new.

| Rule | Where it is tested |
| --- | --- |
| The same operation with other content is not a retry | `the_same_operation_with_other_content_is_not_a_retry` in this file |

## The design

# Ownership

This file owns the Ledger Core `security_contracts/replay_constraints` contract for protected ledger predicate caller. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/security_contracts/replay_constraints.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1422](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1422).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Distinguish retry of same operation and proof-bound data from a new or changed effect request; leave durability to owner readback.

A verified authorization input never proves durable effect or grants adjacent access.

**File-specific invariant:** Replay-reference record preserves original operation identifier and exact immutable payload edition; supplied historical outcome pointer is not permission to issue another request.

# Integration

```text
current independently issued authorization and stored decision references
   ↓
rust/crates/kernel/ledger-core/src/security_contracts/replay_constraints.rs
   ↓
protected ledger predicate caller
```

Logical typed contract: ActorRef, Scope, DecisionEdition, OperationIdentity, EvidenceRef. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped security contracts work. Use typed minimal evidence references and no credentials; redact before returning safe errors. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Use typed minimal evidence references and no credentials; redact before returning safe errors. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for WrongScope, DecisionExpired, EvidenceMismatch. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with ActorRef, Scope, DecisionEdition, OperationIdentity, EvidenceRef. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

[LC99-05 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, revoke access or change approved content while keeping visible IDs the same. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

**File-specific proposed acceptance (NotRun):** Two synthetic retry descriptors share operation ID but differ payload editions. Read comparison exposes conflict and supplied original outcome metadata without sending replay or transaction.

Original acceptance trace: `LC99-05`. This is design qualification only; execution and owner acceptance remain NotRun.
