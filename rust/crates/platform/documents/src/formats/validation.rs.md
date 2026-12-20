<!-- Validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the Documents `formats/validation` contract for scoped content or render adapter. Its implementation or test destination, `rust/crates/platform/documents/src/formats/validation.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit. The pinned owner design declares `src/formats/validation.rs` at line 532.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Validate the full content under bounded selected parser and declared scope; classify malformed versus unsupported. Filename extension is neither content qualification nor permission.

# Integration

~~~text
declared media and bounded trusted observation
   ↓
Validation
   ↓
scoped content or render adapter
~~~

# Scalability

No semantic limit is imposed on eligible scoped formats work. Bound parser work and inspect only supported requested operations. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Bound parser work and inspect only supported requested operations. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnknownFormat, MediaMismatch, Malformed. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with DeclaredType, ObservedFormat, ParserEdition, CapabilityGrade. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** Given: A file's suffix suggests PDF, but the bounded selected parser does not confirm the format. Expected: Preserve legacy suffix classification as compatibility metadata only. Qualified ingestion refuses unsupported/contradictory media.
