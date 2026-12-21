# Ownership

This file owns the Documents `relationships/mod` contract for authorized evidence or link reader. Its implementation or test destination, `rust/crates/platform/documents/src/relationships/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

Exact repository placement verified against pinned master line 718; planned design only, not implementation evidence.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose typed document links without authorizing ledger or organisation changes.

Reference integrity and current link visibility are independent outcomes.

Reconciliation rule: Compose typed relation descriptors; missing backlinks are incomplete evidence, not no relationship. Direct verified child set: relation.rs, relation_type.rs, graph.rs, traversal.rs, validation.rs, backlinks.rs, external.rs, evidence.rs.

# Integration

```text
supported relation kind and owner document references
   ↓
rust/crates/platform/documents/src/relationships/mod.rs
   ↓
authorized evidence or link reader
```

Logical typed contract: SourceEdition, TargetEdition, RelationKind, Scope, Coverage. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped relationships work. Track visited stable IDs and bound traversal without disclosing hidden peers. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Track visited stable IDs and bound traversal without disclosing hidden peers. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for WrongRelation, RestrictedEndpoint, IncompleteGraph. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with SourceEdition, TargetEdition, RelationKind, Scope, Coverage. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

File-specific proposed acceptance (NotRun): A relationship report returns one linked document and missing backlink page; report partial.

[DOC100-01 acceptance](../../VIMBAI-DOCUMENTS-DESIGN.md) (NotRun). In this module, replace a linked edition with another of the same display number and reject mismatched identity. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
