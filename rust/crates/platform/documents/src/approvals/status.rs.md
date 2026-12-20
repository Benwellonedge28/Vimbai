<!-- Approvals / status; planned design only, no implementation claimed. -->

# Ownership

This file owns the Documents `approvals/status` contract for issuance guard. Its implementation or test destination, `rust/crates/platform/documents/src/approvals/status.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result. No protected effect is executed here.

# Invariants

Distinguish requested, approved, expired, invalidated and unknown; no inference from renderer or provider acknowledgement. An earlier approval cannot cover edited content without an applicable new decision. Metadata is not content verification, publication, or financial evidence; preserve the exact immutable edition.

# Integration

~~~text
exact proposed edition and owner decision evidence
   ↓
Approvals / status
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

**Proposed; NotRun.** DOC100-10: Given: Edition A is issued and approved. Editing it creates edition B and an existing retrieval makes A readable under current authority. Expected: Preserve A and its approval unchanged. B remains separate and requires applicable approval/issue evidence; no silent publishing. Supplemental module check: Approve edition a then edit to b and require a verified new applicable decision. At src/approvals/status.rs, use an isolated fixture for this contract: Distinguish requested, approved, expired, invalidated and unknown; no inference from renderer or provider acknowledgement. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
