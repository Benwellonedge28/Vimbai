<!-- Validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the Documents `schemas/validation` contract for authoritative document validator. Its implementation or test destination, `rust/crates/platform/documents/src/schemas/validation.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit. The pinned owner design declares `src/schemas/validation.rs` at line 446.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Return field-level paths and stable errors without stripping unrecognized fields that matter to approved meaning. Structural validation never establishes business or financial correctness.

# Integration

~~~text
versioned document shapes and source values
   ↓
Validation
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

**Proposed; NotRun.** Given: A required amount has explicit zero in one edition and is absent, redacted or null in others. Expected: Preserve all states and reject any nonqualifying required value. No silent default or false financial validation.
