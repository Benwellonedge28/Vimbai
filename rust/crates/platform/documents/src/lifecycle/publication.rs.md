# Ownership

This file owns the Documents `lifecycle/publication` contract for document reader or authorized workflow. Its implementation or test destination, `rust/crates/platform/documents/src/lifecycle/publication.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

Exact repository placement verified against pinned master line 646; planned design only, not implementation evidence.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Record eligible edition, audience and publication receipt independently of artifact generation or delivery.

Draft, approved, issued, published and delivered are separate facts.

Reconciliation rule: A publication record distinguishes proposed edition from observed publication receipt.

# Integration

```text
exact edition, current decision and actual owner receipts
   ↓
rust/crates/platform/documents/src/lifecycle/publication.rs
   ↓
document reader or authorized workflow
```

Logical typed contract: DocumentEdition, ExpectedRevision, DecisionRef, LifecycleReceipt. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped lifecycle work. Never conflate cancellation of work with rollback of a committed owner effect. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Never conflate cancellation of work with rollback of a committed owner effect. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for StaleRevision, HoldActive, UnknownOutcome. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with DocumentEdition, ExpectedRevision, DecisionRef, LifecycleReceipt. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

File-specific proposed acceptance (NotRun): Edition 2 proposed while edition 1 published; do not report edition 2 published.

[DOC100-10 acceptance](../../VIMBAI-DOCUMENTS-DESIGN.md) (NotRun). In this module, amend an issued edition and verify prior bytes, approvals and delivery history remain unchanged. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
