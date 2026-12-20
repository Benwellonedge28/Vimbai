<!-- Validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the Documents `registry/validation` contract for definition or template resolver. Its implementation or test destination, `rust/crates/platform/documents/src/registry/validation.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit. The pinned owner design declares `src/registry/validation.rs` at line 414.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Report typed unavailable, invalid or incompatible definition dependencies; do not infer semantic validity from decode. Staging, activation and historical readability are separate.

# Integration

~~~text
versioned registered definitions and dependency decisions
   ↓
Validation
   ↓
definition or template resolver
~~~

# Scalability

No semantic limit is imposed on eligible scoped registry work. Validate dependency graphs with bounded traversal and explicit cycles. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Validate dependency graphs with bounded traversal and explicit cycles. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for AmbiguousDefinition, MissingDependency, UnsupportedEdition. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with DefinitionId, Namespace, Edition, DependencySet, LifecycleGrade. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** Given: A proposed definition references an unavailable parent edition; the existing definition still resolves. Expected: Keep the proposed revision staged and reject activation without changing existing resolution.
