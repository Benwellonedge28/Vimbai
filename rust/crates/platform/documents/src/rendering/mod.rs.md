# Ownership

This file owns the Documents `rendering/mod` contract for authorized preview or issuance workflow. Its implementation or test destination, `rust/crates/platform/documents/src/rendering/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

Exact repository placement verified against pinned master line 548; planned design only, not implementation evidence.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose renderer contracts without authoring business meaning, issuing or delivering a document.

Complete verified rendering and publication are separate.

Reconciliation rule: A render observation preserves representation profile and actual coverage independently from the publication status of the document.

# Integration

```text
validated composition and scoped approved assets
   ↓
rust/crates/platform/documents/src/rendering/mod.rs
   ↓
authorized preview or issuance workflow
```

Logical typed contract: CompositionRef, RenderingProfile, ArtifactRef, ActualCoverage. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped rendering work. Bound buffering and keep partial output outside final artifact identity. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Bound buffering and keep partial output outside final artifact identity. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for IncompleteRender, MissingAsset, UnsupportedProfile. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with CompositionRef, RenderingProfile, ArtifactRef, ActualCoverage. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

File-specific proposed acceptance (NotRun): A synthetic three-page preview has only two pages observed; record partial rendering and no publication result.

[DOC100-06 acceptance](../../VIMBAI-DOCUMENTS-DESIGN.md) (NotRun). In this module, interrupt renderer output mid-page and verify no final artifact receipt is published. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
