<!-- Rendering / pagination; planned design only, no implementation claimed. -->

# Ownership

This file owns the Documents `rendering/pagination` contract for authorized preview or issuance workflow. Its implementation or test destination, `rust/crates/platform/documents/src/rendering/pagination.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) and is not implemented at this commit.

# Does not own

This file does not own domain business rules, identity issuance, storage durability, primary workflow execution, cryptographic primitives or canonical ledger effects. Read those from their owning services; this module composes them for its declared result. No protected effect is executed here.

# Invariants

Keep layout stable with the same font metrics and profile; resource exhaustion returns an incomplete result, not truncated final. Complete verified rendering and publication are separate. Metadata is not content verification, publication, or financial evidence; preserve the exact immutable edition.

# Integration

~~~text
validated composition and scoped approved assets
   ↓
Rendering / pagination
   ↓
authorized preview or issuance workflow
~~~

# Scalability

No semantic limit is imposed on eligible scoped rendering work. Bound buffering and keep partial output outside final artifact identity. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Bound buffering and keep partial output outside final artifact identity. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for IncompleteRender, MissingAsset, UnsupportedProfile. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with CompositionRef, RenderingProfile, ArtifactRef, ActualCoverage. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** DOC100-06: Given: A valid preview exists, but a later final render is interrupted and input edition changes. Expected: Preview remains marked preview. No final issued artifact, and an approval scoped to the prior edition cannot carry over. Supplemental module check: Interrupt renderer output mid-page and verify no final artifact receipt is published. At src/rendering/pagination.rs, use an isolated fixture for this contract: Keep layout stable with the same font metrics and profile; resource exhaustion returns an incomplete result, not truncated final. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
