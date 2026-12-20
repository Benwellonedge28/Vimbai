<!-- Foundation / ownership; planned design only, no implementation claimed. -->

# Ownership

This file owns the Documents `foundation/ownership` contract for authorized document consumer. Its implementation or test destination, `rust/crates/platform/documents/src/foundation/ownership.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result. No protected effect is executed here.

# Invariants

Identify authoritative Book or organisation ownership evidence without issuing roles, permissions or account relationships. Document, immutable edition and binary content retain distinct scoped identities. Metadata is not content verification, publication, or financial evidence; preserve the exact immutable edition.

# Integration

~~~text
canonical Book scope and source edition
   ↓
Foundation / ownership
   ↓
authorized document consumer
~~~

# Scalability

No semantic limit is imposed on eligible scoped foundation work. Bound all reads to explicitly scoped edition handles. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Bound all reads to explicitly scoped edition handles. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for WrongScope, UnavailableEdition, InvalidBinding. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with Scope, DocumentId, EditionId, ContentRef, Coverage. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** DOC100-01: Given: A Book contains two document IDs referring to identical bytes, and a separate Book's attachment shares the same content reference. Expected: Preserve identity, edition and permissions separately; never use matching content as authority to disclose the other attachment. Supplemental module check: Compare same bytes referenced by two distinct editions and their independent permissions. At src/foundation/ownership.rs, use an isolated fixture for this contract: Identify authoritative Book or organisation ownership evidence without issuing roles, permissions or account relationships. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
