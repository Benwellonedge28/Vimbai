<!-- Finalisation; planned design only, no implementation claimed. -->

# Ownership

This file owns the Documents `ingestion/finalisation` contract for document repository. Its implementation or test destination, `rust/crates/platform/documents/src/ingestion/finalisation.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit. The pinned owner design declares `src/ingestion/finalisation.rs` at line 590.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Require committed content binding and metadata in a qualified owner receipt before returning document-ready. Content upload is staged until complete verified metadata/content binding.

# Integration

~~~text
scoped upload stream and observed provider receipts
   ↓
Finalisation
   ↓
document repository
~~~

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

**Proposed; NotRun.** Given: Resuming an upload repeats an exact verified chunk, then sends changed bytes into an already accepted range. Expected: Exact repeat is idempotent. Conflicting overlap is refused and no durable complete document is advertised.
