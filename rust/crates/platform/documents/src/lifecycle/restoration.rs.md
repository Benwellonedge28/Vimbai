<!-- Lifecycle / restoration; planned design only, no implementation claimed. -->

# Ownership

This file owns the Documents `lifecycle/restoration` contract for document reader or authorized workflow. Its implementation or test destination, `rust/crates/platform/documents/src/lifecycle/restoration.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result. No protected or external action runs here.

# Invariants

Restore recoverable record under current authority and preserve history, without creating approval or re-publication. Draft, approved, issued, published and delivered are separate facts. Return a scoped immutable edition record or its status. Metadata is not consent, content verification, publication, or financial evidence.

# Integration

~~~text
exact edition, current decision and actual owner receipts
   ↓
Lifecycle / restoration
   ↓
document reader or authorized workflow
~~~

# Scalability

No semantic limit is imposed on eligible scoped lifecycle work. Never conflate cancellation of work with rollback of a committed owner effect. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Never conflate cancellation of work with rollback of a committed owner effect. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for StaleRevision, HoldActive, UnknownOutcome. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with DocumentEdition, ExpectedRevision, DecisionRef, LifecycleReceipt. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** DOC100-10: Given: Edition A is issued and approved. Editing it creates edition B and an existing retrieval makes A readable under current authority. Expected: Preserve A and its approval unchanged. B remains separate and requires applicable approval/issue evidence; no silent publishing. Supplemental module check: Amend an issued edition and verify prior bytes, approvals and delivery history remain unchanged. Exercise only this named module boundary as a synthetic fixture; verify restore recoverable record under current authority and preserve history, without creating approval or re-publication. Supply a competing observation with identical presentation but conflicting provenance; prior authority remains unchanged and no protected effect is inferred.
