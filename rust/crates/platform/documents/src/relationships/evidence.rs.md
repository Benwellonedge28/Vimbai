<!-- Relationships / evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Documents `relationships/evidence` contract for authorized evidence or link reader. Its implementation or test destination, `rust/crates/platform/documents/src/relationships/evidence.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result. No protected or external action runs here.

# Invariants

Keep permission, link fact and related owner receipt independent; a relationship is not settlement evidence. Reference integrity and current link visibility are independent outcomes. Return a scoped immutable edition record or its status. Metadata is not consent, content verification, publication, or financial evidence.

# Integration

~~~text
supported relation kind and owner document references
   ↓
Relationships / evidence
   ↓
authorized evidence or link reader
~~~

# Scalability

No semantic limit is imposed on eligible scoped relationships work. Track visited stable IDs and bound traversal without disclosing hidden peers. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Track visited stable IDs and bound traversal without disclosing hidden peers. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for WrongRelation, RestrictedEndpoint, IncompleteGraph. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with SourceEdition, TargetEdition, RelationKind, Scope, Coverage. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** DOC100-01: Given: A Book contains two document IDs referring to identical bytes, and a separate Book's attachment shares the same content reference. Expected: Preserve identity, edition and permissions separately; never use matching content as authority to disclose the other attachment. Supplemental module check: Replace a linked edition with another of the same display number and reject mismatched identity. Exercise only this named module boundary as a synthetic fixture; verify keep permission, link fact and related owner receipt independent; a relationship is not settlement evidence. Supply a competing observation with identical presentation but conflicting provenance; prior authority remains unchanged and no protected effect is inferred.
