# src/security_contracts/signature_evidence.rs

## As built, 2027-01-01

A signature check's result, as Security reports it, for one edition of one record in one Book. A valid signature says who signed those bytes; it says nothing about whether the entries were posted or the history is complete.

| Rule | Where it is tested |
| --- | --- |
| A valid signature over another edition supports nothing here | `a_valid_signature_over_another_edition_supports_nothing_here` in this file |

## The design

# Ownership

This file owns the Ledger Core `security_contracts/signature_evidence` contract for protected ledger predicate caller. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/security_contracts/signature_evidence.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1418](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1418).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Consume approved verification result for declared source edition and scope; a passed signature alone proves neither posting nor history completeness.

A verified authorization input never proves durable effect or grants adjacent access.

**File-specific invariant:** Signature evidence record stores supplied opaque verifier-result pointer and source edition/coverage descriptor, not raw signature or proof verification.

# Integration

```text
current independently issued authorization and stored decision references
   ↓
rust/crates/kernel/ledger-core/src/security_contracts/signature_evidence.rs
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

**File-specific proposed acceptance (NotRun):** Two fictional result descriptors share valid label, one references different source edition. Reader records mismatch and does not infer posting or perform cryptography.

Original acceptance trace: `LC99-05`. This is design qualification only; execution and owner acceptance remain NotRun.
