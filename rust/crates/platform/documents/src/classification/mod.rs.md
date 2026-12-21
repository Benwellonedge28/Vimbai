# Ownership

This file owns the Documents `classification/mod` contract for authorized document reader. Its implementation or test destination, `rust/crates/platform/documents/src/classification/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

Exact repository placement verified against pinned master line 417; planned design only, not implementation evidence.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose document categories and confidentiality labels independently of the access decision.

Classification supports current permission evaluation but does not itself grant access.

Reconciliation rule: Compose taxonomy and evidence descriptors retaining reviewed edition and class assignment separately. Direct verified child set: document_type.rs, categories.rs, taxonomy.rs, labels.rs, sensitivity.rs, classification_rules.rs, reclassification.rs, evidence.rs.

# Integration

```text
document type evidence and approved scoped policy
   ↓
rust/crates/platform/documents/src/classification/mod.rs
   ↓
authorized document reader
```

Logical typed contract: TypeRef, TaxonomyEdition, SensitivityDecision, SourceEdition. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped classification work. Avoid disclosing restricted field or label data in list results. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Avoid disclosing restricted field or label data in list results. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnsupportedCategory, IndeterminateSensitivity, WrongScope. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with TypeRef, TaxonomyEdition, SensitivityDecision, SourceEdition. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

File-specific proposed acceptance (NotRun): A label is proposed under taxonomy v2 but last reviewed uses v1; do not qualify v2 automatically.

[DOC100-04 acceptance](../../VIMBAI-DOCUMENTS-DESIGN.md) (NotRun). In this module, reclassify a derivative as restricted and verify search and preview do not disclose it. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
