<!-- Templates / versioning; planned design only, no implementation claimed. -->

# Ownership

This file owns the Documents `templates/versioning` contract for document composer. Its implementation or test destination, `rust/crates/platform/documents/src/templates/versioning.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result. No protected effect is executed here.

# Invariants

Preserve old definitions and artifacts after template update; rerendering new edition is a distinct output. Preview and final output do not imply approval, issuance or delivery. Metadata is not content verification, publication, or financial evidence; preserve the exact immutable edition.

# Integration

~~~text
pinned template definition and approved inputs
   ↓
Templates / versioning
   ↓
document composer
~~~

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

**Proposed; NotRun.** DOC100-06: Given: A valid preview exists, but a later final render is interrupted and input edition changes. Expected: Preview remains marked preview. No final issued artifact, and an approval scoped to the prior edition cannot carry over. Supplemental module check: Change a required parent/version or remove an input and refuse a final result. At src/templates/versioning.rs, use an isolated fixture for this contract: Preserve old definitions and artifacts after template update; rerendering new edition is a distinct output. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
