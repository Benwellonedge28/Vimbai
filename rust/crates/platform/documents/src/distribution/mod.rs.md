# Ownership

This file owns the Documents `distribution/mod` contract for delivery workflow or evidence reader. Its implementation or test destination, `rust/crates/platform/documents/src/distribution/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

Exact repository placement verified against [pinned master](../../VIMBAI-DOCUMENTS-DESIGN.md) line 941 for `rust/crates/platform/documents/src/distribution/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose authorized publication/delivery follow-up without asserting recipient receipt or external posting.

A target recipient, queued request or provider acceptance is not verified delivery.

Reconciliation rule: Expose exactly package, recipients, authorization, sharing, expiry, revocation, delivery_request and delivery_evidence descriptors; provider acknowledgement and recipient receipt remain distinct observations.

Exact direct planned child contracts: `authorization.rs.md`, `delivery_evidence.rs.md`, `delivery_request.rs.md`, `expiry.rs.md`, `package.rs.md`, `recipients.rs.md`, `revocation.rs.md`, `sharing.rs.md`.

# Integration

```text
authorized publication edition and audience selection
   ↓
rust/crates/platform/documents/src/distribution/mod.rs
   ↓
delivery workflow or evidence reader
```

Logical typed contract: PublicationRef, Edition, AudienceScope, AttemptId, DeliveryEvidence. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped distribution work. Stream only authorized audience-specific editions; bound retries to original request identity. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Stream only authorized audience-specific editions; bound retries to original request identity. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for AudienceMismatch, ExpiredScope, DeliveryUnknown. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with PublicationRef, Edition, AudienceScope, AttemptId, DeliveryEvidence. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

File-specific proposed acceptance (NotRun): Given eight synthetic catalogue descriptors and a supplied delivery request status Accepted with recipient receipt Unknown, inspect the catalogue and preserve both statuses without sending or publishing anything.

Case trace: [VIMBAI-DOCUMENTS-DESIGN.md](../../VIMBAI-DOCUMENTS-DESIGN.md) / DOC100-12.

[DOC100-12 acceptance](../../VIMBAI-DOCUMENTS-DESIGN.md) (NotRun). In this module, receive provider acceptance with no delivery receipt and keep delivery unknown. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
