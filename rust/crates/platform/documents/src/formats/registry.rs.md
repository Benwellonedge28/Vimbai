<!-- Formats / registry; planned design only, no implementation claimed. -->

# Ownership

This file owns the Documents `formats/registry` contract for scoped content or render adapter. Its implementation or test destination, `rust/crates/platform/documents/src/formats/registry.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result. No protected effect is executed here.

# Invariants

Map approved format capabilities and aliases under a pinned profile without treating unsupported conversions as safe. Filename extension is neither content qualification nor permission. Metadata is not content verification, publication, or financial evidence; preserve the exact immutable edition.

# Integration

~~~text
declared media and bounded trusted observation
   ↓
Formats / registry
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

**Proposed; NotRun.** DOC100-07: Given: A file's suffix suggests PDF, but the bounded selected parser does not confirm the format. Expected: Preserve legacy suffix classification as compatibility metadata only. Qualified ingestion refuses unsupported/contradictory media. Supplemental module check: Give contradictory extension and observed format, and refuse qualified finalization. At src/formats/registry.rs, use an isolated fixture for this contract: Map approved format capabilities and aliases under a pinned profile without treating unsupported conversions as safe. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
