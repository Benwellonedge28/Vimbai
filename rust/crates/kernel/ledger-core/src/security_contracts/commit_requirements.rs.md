# src/security_contracts/commit_requirements.rs

## As built, 2027-01-01

A protected write needs two things, held apart: the authority to make it, and the store's confirmation that it was made. Either alone is not a committed, permitted write.

| Rule | Where it is tested |
| --- | --- |
| A receipt without authority is named and not passed | `a_receipt_without_authority_is_named_and_not_passed` in this file |

## The design

# Ownership

This file owns the Ledger Core `security_contracts/commit_requirements` contract for protected ledger predicate caller. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/security_contracts/commit_requirements.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1425](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1425).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Separate accepted auth/approval evidence from adapter-confirmed durable effect; protected write requires both applicable obligations.

A verified authorization input never proves durable effect or grants adjacent access.

**File-specific invariant:** Commit qualification descriptor keeps supplied authority and review references independent from durable owner receipt and observed effect membership.

# Integration

```text
current independently issued authorization and stored decision references
   ↓
rust/crates/kernel/ledger-core/src/security_contracts/commit_requirements.rs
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

**File-specific proposed acceptance (NotRun):** Two toy proposed effect records cite a review pointer but one lacks receipt reference. Reader preserves authority-evidence and outcome-coverage fields independently, no actual commit.

Original acceptance trace: `LC99-05`. This is design qualification only; execution and owner acceptance remain NotRun.
