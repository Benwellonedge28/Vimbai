<!-- Attachments / relationships; planned design only, no implementation claimed. -->

# Ownership

This file owns the Documents `attachments/relationships` contract for authorized document consumer. Its implementation or test destination, `rust/crates/platform/documents/src/attachments/relationships.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result. No protected effect is executed here.

# Invariants

Validate parent/child types and exact shared scope; a linked attachment cannot implicitly grant reader access. A link is not an access grant; complete membership requires independent proof. Metadata is not content verification, publication, or financial evidence; preserve the exact immutable edition.

# Integration

~~~text
scoped immutable attachment and parent edition
   ↓
Attachments / relationships
   ↓
authorized document consumer
~~~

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

**Proposed; NotRun.** DOC100-01: Given: A Book contains two document IDs referring to identical bytes, and a separate Book's attachment shares the same content reference. Expected: Preserve identity, edition and permissions separately; never use matching content as authority to disclose the other attachment. Supplemental module check: Attach unauthorized content to an authorized parent and verify no inherited grant. At src/attachments/relationships.rs, use an isolated fixture for this contract: Validate parent/child types and exact shared scope; a linked attachment cannot implicitly grant reader access. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
