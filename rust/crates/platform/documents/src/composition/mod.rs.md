# Ownership

This file owns the Documents `composition/mod` contract for renderer. Its implementation or test destination, `rust/crates/platform/documents/src/composition/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

Exact repository placement verified against pinned master line 504; planned design only, not implementation evidence.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose stable composition interfaces without mutating or committing document states.

Keep authoritative facts exact and source-bound; composition cannot approve or issue.

Reconciliation rule: Expose versioned section, table and binding descriptors without invoking expressions or mutating external records. Direct verified child set: builder.rs, binding.rs, sections.rs, tables.rs, expressions.rs, references.rs, validation.rs, canonical.rs.

# Integration

```text
approved typed facts and validated template
   ↓
rust/crates/platform/documents/src/composition/mod.rs
   ↓
renderer
```

Logical typed contract: CompositionVersion, RequiredBlocks, ScopedValueRef, Coverage. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped composition work. Bound tree/section assembly and preserve ordered resume states if supported. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Bound tree/section assembly and preserve ordered resume states if supported. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for InvalidBinding, MissingSection, UnresolvedReference. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with CompositionVersion, RequiredBlocks, ScopedValueRef, Coverage. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

File-specific proposed acceptance (NotRun): A template references two section IDs but only one source revision present; qualify composition as incomplete.

[DOC100-06 acceptance](../../VIMBAI-DOCUMENTS-DESIGN.md) (NotRun). In this module, alter one required reference while holding display output identical. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
