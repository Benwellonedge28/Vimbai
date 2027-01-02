# src/security_contracts/approval_binding.rs

## As built, 2027-01-01

An approval is for one exact edition of what was approved. After an amendment the old approval still stands in the record, but it does not approve the amended edition.

| Rule | Where it is tested |
| --- | --- |
| An approval of edition one does not approve edition two | `an_approval_of_edition_one_does_not_approve_edition_two` in this file |

## The design

# Ownership

This file owns the Ledger Core `security_contracts/approval_binding` contract for protected ledger predicate caller. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/security_contracts/approval_binding.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1415](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1415).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Require approval for specific immutable version; an amendment needs applicable current approval.

A verified authorization input never proves durable effect or grants adjacent access.

**File-specific invariant:** Approval binding record retains independently supplied decision pointer and exact immutable operation edition; historical approval is not present authority or evidence of posting.

# Integration

```text
current independently issued authorization and stored decision references
   ↓
rust/crates/kernel/ledger-core/src/security_contracts/approval_binding.rs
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

**File-specific proposed acceptance (NotRun):** Two synthetic proposed revisions share amount but only earlier revision cites supplied approval pointer. Reader displays evidence mismatch for newer edition and makes no decision.

Original acceptance trace: `LC99-05`. This is design qualification only; execution and owner acceptance remain NotRun.
