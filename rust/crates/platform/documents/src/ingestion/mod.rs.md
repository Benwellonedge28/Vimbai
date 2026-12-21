# Ownership

This file owns the Documents `ingestion/mod` contract for document repository. Its implementation or test destination, `rust/crates/platform/documents/src/ingestion/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

Exact repository placement verified against pinned master line 580; planned design only, not implementation evidence.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose scoped upload, staged validation and finalisation without creating accounting or custody effects.

Content upload is staged until complete verified metadata/content binding.

Reconciliation rule: Ingestion metadata distinguishes reported observed content coverage from final independently qualified artifact identity.

# Integration

```text
scoped upload stream and observed provider receipts
   ↓
rust/crates/platform/documents/src/ingestion/mod.rs
   ↓
document repository
```

Logical typed contract: UploadId, RangeMap, ScopedMetadata, OriginalOperation, Receipt. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped ingestion work. Use bounded buffers, current authorization and restart/retry boundaries. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Use bounded buffers, current authorization and restart/retry boundaries. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for Gap, ConflictingChunk, ExpiredScope. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with UploadId, RangeMap, ScopedMetadata, OriginalOperation, Receipt. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

File-specific proposed acceptance (NotRun): A synthetic sample declares ten portions but reports nine observed; preserve incomplete coverage and no final artifact qualification.

[DOC100-08 acceptance](../../VIMBAI-DOCUMENTS-DESIGN.md) (NotRun). In this module, repeat compatible chunk, then a changed overlapping chunk, and require exact ready/failed distinctions. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
