<!-- Classification / classification rules; planned design only, no implementation claimed. -->

# Ownership

This file owns the Documents `classification/classification_rules` contract for authorized document reader. Its implementation or test destination, `rust/crates/platform/documents/src/classification/classification_rules.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result. No protected or external action runs here.

# Invariants

Apply pinned inputs and rule versions deterministically; do not accept OCR confidence as proof of classification. Classification supports current permission evaluation but does not itself grant access. Return a scoped immutable edition record or its status. Metadata is not consent, content verification, publication, or financial evidence.

# Integration

~~~text
document type evidence and approved scoped policy
   ↓
Classification / classification rules
   ↓
authorized document reader
~~~

# Scalability

No semantic limit is imposed on eligible scoped classification work. Avoid disclosing restricted field or label data in list results. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Avoid disclosing restricted field or label data in list results. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnsupportedCategory, IndeterminateSensitivity, WrongScope. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with TypeRef, TaxonomyEdition, SensitivityDecision, SourceEdition. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** DOC100-04: Given: An authorized reclassification restricts a previously visible attachment, while a stale index and preview still exist. Expected: Current access check prevents search, preview and link disclosure; old render success does not grant read or export. Supplemental module check: Reclassify a derivative as restricted and verify search and preview do not disclose it. Exercise only this named module boundary as a synthetic fixture; verify apply pinned inputs and rule versions deterministically; do not accept OCR confidence as proof of classification. Supply a competing observation with identical presentation but conflicting provenance; prior authority remains unchanged and no protected effect is inferred.
