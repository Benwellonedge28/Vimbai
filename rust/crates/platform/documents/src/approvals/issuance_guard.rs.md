<!-- Issuance Guard; planned design only, no implementation claimed. -->

# Ownership

This file owns the Documents `approvals/issuance_guard` contract for issuance guard. Its implementation or test destination, `rust/crates/platform/documents/src/approvals/issuance_guard.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit. The pinned owner design declares `src/approvals/issuance_guard.rs` at line 796.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Evaluate completeness of applicable approvals at issue commit without turning approval into financial status. An earlier approval cannot cover edited content without an applicable new decision.

# Integration

~~~text
exact proposed edition and owner decision evidence
   ↓
Issuance Guard
   ↓
issuance guard
~~~

# Scalability

No semantic limit is imposed on eligible scoped approvals work. Read scoped decisions incrementally and fail safe in incomplete approval sets. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Read scoped decisions incrementally and fail safe in incomplete approval sets. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for ApprovalMissing, Expired, EvidenceMismatch. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with Edition, ApprovalRef, AuthorizedAction, PolicyEdition, DecisionStatus. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** Given: Edition A is issued and approved. Editing it creates edition B and an existing retrieval makes A readable under current authority. Expected: Preserve A and its approval unchanged. B remains separate and requires applicable approval/issue evidence; no silent publishing.
