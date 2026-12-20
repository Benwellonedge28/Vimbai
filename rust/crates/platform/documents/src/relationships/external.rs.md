<!-- External; planned design only, no implementation claimed. -->

# Ownership

This file owns the Documents `relationships/external` contract for authorized evidence or link reader. Its implementation or test destination, `rust/crates/platform/documents/src/relationships/external.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit. The pinned owner design declares `src/relationships/external.rs` at line 725.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Represent external references as namespace plus identifier; not an instruction to visit or trust a URL. Reference integrity and current link visibility are independent outcomes.

# Integration

~~~text
supported relation kind and owner document references
   ↓
External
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

**Proposed; NotRun.** Given: A Book contains two document IDs referring to identical bytes, and a separate Book's attachment shares the same content reference. Expected: Preserve identity, edition and permissions separately; never use matching content as authority to disclose the other attachment.
