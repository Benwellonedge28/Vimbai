# Ownership

This file owns the Documents `content/mod` contract for edition and attachment owners. Its implementation or test destination, `rust/crates/platform/documents/src/content/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

Exact repository placement verified against pinned master line 593; planned design only, not implementation evidence.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose immutable content lifecycle independently from document instance identity.

Byte equivalence does not merge permissions, editions or retention obligations.

Reconciliation rule: Content identity metadata distinguishes equivalent byte observations from independently named document instances and editions.

# Integration

```text
authorized bytes and versioned content evidence
   ↓
rust/crates/platform/documents/src/content/mod.rs
   ↓
edition and attachment owners
```

Logical typed contract: ContentRef, Length, EditionRef, RangeCoverage, ProviderReceipt. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped content work. Validate ranges incrementally and never dispose content without confirmed reference coverage. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Validate ranges incrementally and never dispose content without confirmed reference coverage. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for IncompleteContent, ByteMismatch, RetentionUnknown. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with ContentRef, Length, EditionRef, RangeCoverage, ProviderReceipt. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

File-specific proposed acceptance (NotRun): Two inert content descriptions have equal byte counts and equal declared digests but different document editions; retain both edition references.

[DOC100-08 acceptance](../../VIMBAI-DOCUMENTS-DESIGN.md) (NotRun). In this module, use duplicate bytes attached in two allowed contexts and remove only the scoped reference requested. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
