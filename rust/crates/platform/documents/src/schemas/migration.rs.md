<!-- Schemas / migration; planned design only, no implementation claimed. -->

# Ownership

This file owns the Documents `schemas/migration` contract for authoritative document validator. Its implementation or test destination, `rust/crates/platform/documents/src/schemas/migration.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result. No protected effect is executed here.

# Invariants

Stage deterministic transformation with exact identity and approved field mapping, and retain immutable earlier editions. Structural validation never establishes business or financial correctness. Metadata is not content verification, publication, or financial evidence; preserve the exact immutable edition.

# Integration

~~~text
versioned document shapes and source values
   ↓
Schemas / migration
   ↓
authoritative document validator
~~~

# Scalability

No semantic limit is imposed on eligible scoped schemas work. Budget structural traversal and preserve required declared meaning. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Budget structural traversal and preserve required declared meaning. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for InvalidShape, UnsupportedExtension, MissingField. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with SchemaRef, Edition, TypedField, Coverage, FieldIssue. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** DOC100-05: Given: A required amount has explicit zero in one edition and is absent, redacted or null in others. Expected: Preserve all states and reject any nonqualifying required value. No silent default or false financial validation. Supplemental module check: Compare absent, explicit null, observed zero and redacted field cases. At src/schemas/migration.rs, use an isolated fixture for this contract: Stage deterministic transformation with exact identity and approved field mapping, and retain immutable earlier editions. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
