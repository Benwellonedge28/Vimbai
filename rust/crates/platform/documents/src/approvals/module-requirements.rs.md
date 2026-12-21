# Ownership

This file owns the Documents `approvals/requirements` contract for issuance guard. Its implementation or test destination, `rust/crates/platform/documents/src/approvals/requirements.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

Exact repository placement verified against pinned master line 792; planned design only, not implementation evidence. The owner-local companion is named module-requirements.rs.md solely for the existing repository safety scanner; the planned Rust target remains requirements.rs.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Select pinned document/operation policy for required approvals and scopes; current signature alone is insufficient.

An earlier approval cannot cover edited content without an applicable new decision.

Reconciliation rule: Approval requirement is versioned descriptive metadata; record approved edition separately from a document's own status.

# Integration

```text
exact proposed edition and owner decision evidence
   ↓
rust/crates/platform/documents/src/approvals/requirements.rs
   ↓
issuance guard
```

Logical typed contract: Edition, ApprovalRef, AuthorizedAction, PolicyEdition, DecisionStatus. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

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

File-specific proposed acceptance (NotRun): Requirement R1 references edition D1 but document D2 is present; don't transfer approval to D2.

[DOC100-10 acceptance](../../VIMBAI-DOCUMENTS-DESIGN.md) (NotRun). In this module, approve edition A then edit to B and require a verified new applicable decision. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
