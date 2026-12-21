# Ownership

This file owns the Documents `attachments/mod` contract for authorized document consumer. Its implementation or test destination, `rust/crates/platform/documents/src/attachments/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

Exact repository placement verified against pinned master line 606; planned design only, not implementation evidence.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose evidence-bound attachment membership without changing parent financial status.

A link is not an access grant; complete membership requires independent proof.

Reconciliation rule: Compose attachment descriptor, collection and relationship references with independent lifecycle evidence. Direct verified child set: attachment.rs, collection.rs, relationships.rs, validation.rs, lifecycle.rs.

# Integration

```text
scoped immutable attachment and parent edition
   ↓
rust/crates/platform/documents/src/attachments/mod.rs
   ↓
authorized document consumer
```

Logical typed contract: AttachmentId, ParentEdition, ContentRef, Coverage. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped attachments work. Page linked content with scope-checked handles and distinguish withheld records. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Page linked content with scope-checked handles and distinguish withheld records. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnauthorizedLink, MissingMember, DifferentEdition. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with AttachmentId, ParentEdition, ContentRef, Coverage. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

File-specific proposed acceptance (NotRun): Two attachment records share displayed name but have different identifiers; retain distinct relationship and availability.

[DOC100-01 acceptance](../../VIMBAI-DOCUMENTS-DESIGN.md) (NotRun). In this module, attach unauthorized content to an authorized parent and verify no inherited grant. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
