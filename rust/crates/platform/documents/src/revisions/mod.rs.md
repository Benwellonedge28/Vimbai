# Ownership

This file owns the Documents `revisions/mod` contract for authorized document editor or auditor. Its implementation or test destination, `rust/crates/platform/documents/src/revisions/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

Exact repository placement verified against pinned master line 707; planned design only, not implementation evidence.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose immutable editions and safe draft concurrency without mutating issued content.

Only explicit successor editions change current presentation; originals stay immutable.

Reconciliation rule: Compose immutable revision and comparison descriptors; equal bytes do not imply same revision identity. Direct verified child set: revision.rs, history.rs, snapshot.rs, comparison.rs, branching.rs, merge.rs, supersession.rs, integrity.rs.

# Integration

```text
immutable source edition and versioned draft commands
   ↓
rust/crates/platform/documents/src/revisions/mod.rs
   ↓
authorized document editor or auditor
```

Logical typed contract: BaseEdition, DraftBranch, ExpectedRevision, SuccessorRef. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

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

File-specific proposed acceptance (NotRun): Revisions A and B contain equal bytes under different edition IDs; preserve both and separate history.

[DOC100-10 acceptance](../../VIMBAI-DOCUMENTS-DESIGN.md) (NotRun). In this module, issue a document, branch it twice and require review on conflicting overlapping edits. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
