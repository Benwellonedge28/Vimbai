<!-- Revisions / merge; planned design only, no implementation claimed. -->

# Ownership

This file owns the Documents `revisions/merge` contract for authorized document editor or auditor. Its implementation or test destination, `rust/crates/platform/documents/src/revisions/merge.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result. No protected or external action runs here.

# Invariants

Require review of divergent business content and compare-and-set on base/version; no silent last-write-wins. Only explicit successor editions change current presentation; originals stay immutable. Return a scoped immutable edition record or its status. Metadata is not consent, content verification, publication, or financial evidence.

# Integration

~~~text
immutable source edition and versioned draft commands
   ↓
Revisions / merge
   ↓
authorized document editor or auditor
~~~

# Scalability

No semantic limit is imposed on eligible scoped revisions work. Bound comparison chunks and require complete relevant coverage for merge. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Bound comparison chunks and require complete relevant coverage for merge. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for VersionConflict, MissingParent, ConcurrentMerge. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with BaseEdition, DraftBranch, ExpectedRevision, SuccessorRef. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** DOC100-10: Given: Edition A is issued and approved. Editing it creates edition B and an existing retrieval makes A readable under current authority. Expected: Preserve A and its approval unchanged. B remains separate and requires applicable approval/issue evidence; no silent publishing. Supplemental module check: Issue a document, branch it twice and require review on conflicting overlapping edits. Exercise only this named module boundary as a synthetic fixture; verify require review of divergent business content and compare-and-set on base/version; no silent last-write-wins. Supply a competing observation with identical presentation but conflicting provenance; prior authority remains unchanged and no protected effect is inferred.
