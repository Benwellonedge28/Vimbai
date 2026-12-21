# Ownership

This file owns the Documents `extraction/mod` contract for document reviewer or domain reader. Its implementation or test destination, `rust/crates/platform/documents/src/extraction/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

Exact repository placement verified against pinned master line 851; planned design only, not implementation evidence.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose evidence-backed extraction and review, not authoritative accounting recognition.

A placeholder or confidence value is never an independently verified input fact.

Reconciliation rule: Compose extracted value descriptors with independent confidence, review and source provenance. Direct verified child set: request.rs, result.rs, confidence.rs, provenance.rs, review.rs, corrections.rs, status.rs.

# Integration

```text
source bytes and authorized extraction-provider observation
   ↓
rust/crates/platform/documents/src/extraction/mod.rs
   ↓
document reviewer or domain reader
```

Logical typed contract: SourceEdition, EngineEdition, FieldObservation, ReviewEvidence. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped extraction work. Bound extraction and output; keep unknowns distinct and release staging permits. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Bound extraction and output; keep unknowns distinct and release staging permits. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for Placeholder, UnavailableEngine, UnreviewedField. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with SourceEdition, EngineEdition, FieldObservation, ReviewEvidence. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

File-specific proposed acceptance (NotRun): An extracted amount has a confidence entry but no review; retain proposed extracted value without claiming confirmed accuracy.

[DOC100-11 acceptance](../../VIMBAI-DOCUMENTS-DESIGN.md) (NotRun). In this module, preserve raw provider suggestion while a reviewed correction becomes the separate approved value. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
