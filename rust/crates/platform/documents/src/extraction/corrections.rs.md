<!-- Corrections; planned design only, no implementation claimed. -->

# Ownership

This file owns the Documents `extraction/corrections` contract for document reviewer or domain reader. Its implementation or test destination, `rust/crates/platform/documents/src/extraction/corrections.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit. The pinned owner design declares `src/extraction/corrections.rs` at line 857.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Keep corrected value, reviewer and reason linked to original extraction and immutable source revision. A placeholder or confidence value is never an independently verified input fact.

# Integration

~~~text
source bytes and authorized extraction-provider observation
   ↓
Corrections
   ↓
document reviewer or domain reader
~~~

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

**Proposed; NotRun.** Given: A provider returns placeholder OCR with a number; a later scoped review corrects that field using original source evidence. Expected: Persist both observation and reviewed value with exact source/engine provenance. Never promote placeholder text to a verified accounting fact.
