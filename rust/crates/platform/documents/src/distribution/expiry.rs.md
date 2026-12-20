<!-- Distribution / expiry; planned design only, no implementation claimed. -->

# Ownership

This file owns the Documents `distribution/expiry` contract for delivery workflow or evidence reader. Its implementation or test destination, `rust/crates/platform/documents/src/distribution/expiry.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result. No protected effect is executed here.

# Invariants

Apply current scope and explicit expiry at access time; previously valid access is not perpetual. A target recipient, queued request or provider acceptance is not verified delivery. Metadata is not content verification, publication, or financial evidence; preserve the exact immutable edition.

# Integration

~~~text
authorized publication edition and audience selection
   ↓
Distribution / expiry
   ↓
delivery workflow or evidence reader
~~~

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

**Proposed; NotRun.** DOC100-12: Given: A delivery provider accepts a package for an authorized recipient but never returns delivery receipt. Expected: Show accepted, not delivered; retain exact audience and edition and retry only through the original request contract. Supplemental module check: Receive provider acceptance with no delivery receipt and keep delivery unknown. At src/distribution/expiry.rs, use an isolated fixture for this contract: Apply current scope and explicit expiry at access time; previously valid access is not perpetual. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
