<!-- Metadata / custom; planned design only, no implementation claimed. -->

# Ownership

This file owns the Documents `metadata/custom` contract for authorized edition metadata reader. Its implementation or test destination, `rust/crates/platform/documents/src/metadata/custom.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result. No protected or external action runs here.

# Invariants

Use registered namespace and typed encoding; custom attributes cannot override canonical authority fields. Metadata is not a proxy for verified content, scope or financial facts. Return a scoped immutable edition record or its status. Metadata is not consent, content verification, publication, or financial evidence.

# Integration

~~~text
observed technical and owner-supplied descriptors
   ↓
Metadata / custom
   ↓
authorized edition metadata reader
~~~

# Scalability

No semantic limit is imposed on eligible scoped metadata work. Use scoped field subsets with stable bounded paging. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Use scoped field subsets with stable bounded paging. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnknownAttribute, InvalidNamespace, UnavailableEvidence. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with MetadataEdition, Provenance, DeclaredMedia, ObservedMedia. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** DOC100-05: Given: A required amount has explicit zero in one edition and is absent, redacted or null in others. Expected: Preserve all states and reject any nonqualifying required value. No silent default or false financial validation. Supplemental module check: Compare conflicting declared and observed metadata without replacing authoritative content. Exercise only this named module boundary as a synthetic fixture; verify use registered namespace and typed encoding; custom attributes cannot override canonical authority fields. Supply a competing observation with identical presentation but conflicting provenance; prior authority remains unchanged and no protected effect is inferred.
