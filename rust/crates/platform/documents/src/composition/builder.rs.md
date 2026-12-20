<!-- Composition / builder; planned design only, no implementation claimed. -->

# Ownership

This file owns the Documents `composition/builder` contract for renderer. Its implementation or test destination, `rust/crates/platform/documents/src/composition/builder.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result. No protected effect is executed here.

# Invariants

Assemble ordered structural content from approved sources deterministically; missing required data prevents qualified final output. Keep authoritative facts exact and source-bound; composition cannot approve or issue. Metadata is not content verification, publication, or financial evidence; preserve the exact immutable edition.

# Integration

~~~text
approved typed facts and validated template
   ↓
Composition / builder
   ↓
renderer
~~~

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

**Proposed; NotRun.** DOC100-06: Given: A valid preview exists, but a later final render is interrupted and input edition changes. Expected: Preview remains marked preview. No final issued artifact, and an approval scoped to the prior edition cannot carry over. Supplemental module check: Alter one required reference while holding display output identical. At src/composition/builder.rs, use an isolated fixture for this contract: Assemble ordered structural content from approved sources deterministically; missing required data prevents qualified final output. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
