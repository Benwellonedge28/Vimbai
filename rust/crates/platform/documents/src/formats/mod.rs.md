# Ownership

This file owns the Documents `formats/mod` contract for scoped content or render adapter. Its implementation or test destination, `rust/crates/platform/documents/src/formats/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

Exact repository placement verified against pinned master line 528; planned design only, not implementation evidence.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose versioned format support and validated media inference; extension alone remains only a hint.

Filename extension is neither content qualification nor permission.

Reconciliation rule: Registry edition and observed media evidence independently determine reported format support; filename suffix remains presentation metadata.

# Integration

```text
declared media and bounded trusted observation
   ↓
rust/crates/platform/documents/src/formats/mod.rs
   ↓
scoped content or render adapter
```

Logical typed contract: DeclaredType, ObservedFormat, ParserEdition, CapabilityGrade. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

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

File-specific proposed acceptance (NotRun): A synthetic sample labelled .pdf reports plain-text observed media; retain conflicting observations and no qualified format determination.

[DOC100-07 acceptance](../../VIMBAI-DOCUMENTS-DESIGN.md) (NotRun). In this module, give contradictory extension and observed format, and refuse qualified finalization. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
