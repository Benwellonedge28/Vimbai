# Ownership

This file owns the Documents `approvals/mod` contract for issuance guard. Its implementation or test destination, `rust/crates/platform/documents/src/approvals/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

Exact repository placement verified against [pinned master](../../VIMBAI-DOCUMENTS-DESIGN.md) line 791 for `rust/crates/platform/documents/src/approvals/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose document approval workflows while Access Control and Security own decisions and authority.

An earlier approval cannot cover edited content without an applicable new decision.

Reconciliation rule: Expose only the five direct descriptors requirements, requests, evidence, status and issuance_guard. Keep the portable requirements companion at module-requirements.rs.md and mapped to planned requirements.rs. The catalogue owns references, not decisions.

Exact direct planned child contracts: `evidence.rs.md`, `issuance_guard.rs.md`, `requests.rs.md`, `requirements.rs.md`, `status.rs.md`.

# Integration

```text
exact proposed edition and owner decision evidence
   ↓
rust/crates/platform/documents/src/approvals/mod.rs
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

File-specific proposed acceptance (NotRun): Given a synthetic approval observation for edition E1 and a separate proposed edition E2, the façade preserves five descriptors and E1 evidence scope without labelling E2 approved or performing an issuance.

Case trace: [VIMBAI-DOCUMENTS-DESIGN.md](../../VIMBAI-DOCUMENTS-DESIGN.md) / DOC100-10.

[DOC100-10 acceptance](../../VIMBAI-DOCUMENTS-DESIGN.md) (NotRun). In this module, approve edition A then edit to B and require a verified new applicable decision. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
