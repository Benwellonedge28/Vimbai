# Ownership

This file owns the Documents `templates/mod` contract for document composer. Its implementation or test destination, `rust/crates/platform/documents/src/templates/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

Exact repository placement verified against pinned master line 482; planned design only, not implementation evidence.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose versioned presentation templates that do not own document approval or financial calculations.

Preview and final output do not imply approval, issuance or delivery.

Reconciliation rule: A presentation template description retains its exact edition and inherited source reference; preview completeness does not establish issuance.

# Integration

```text
pinned template definition and approved inputs
   ↓
rust/crates/platform/documents/src/templates/mod.rs
   ↓
document composer
```

Logical typed contract: TemplateEdition, ParentRef, TypedBindings, ActualGrade. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped templates work. Use bounded deterministic expression processing and release temporary materials. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Use bounded deterministic expression processing and release temporary materials. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for MissingInput, UnsupportedOverride, InvalidInheritance. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with TemplateEdition, ParentRef, TypedBindings, ActualGrade. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic template editions produce visually identical previews but have distinct parent references; keep both records and no issuance state.

[DOC100-06 acceptance](../../VIMBAI-DOCUMENTS-DESIGN.md) (NotRun). In this module, change a required parent/version or remove an input and refuse a final result. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
