<!-- Accessibility / semantic structure; planned design only, no implementation claimed. -->

# Ownership

This file owns the `accessibility/semantic_structure` document contract for the reader or accessibility verifier. Planned source: `rust/crates/platform/documents/src/accessibility/semantic_structure.rs`, listed in the [pinned Documents design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md). This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities. No protected effect is executed here.

# Invariants

Preserve named headings, logical groups and interactive semantics when supported by output profile. Group qualification: Format-valid artifact cannot prove usable reading order. Metadata is not content verification, publication, or financial evidence; preserve the exact immutable edition.

# Integration

~~~text
semantic composition and actual rendered output
   ↓
Accessibility / semantic structure
   ↓
reader or accessibility verifier
~~~

# Scalability

No semantic limit is imposed on eligible scoped `accessibility` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry ProfileEdition, LayoutOrder, TaggedArtifact, ActualCoverage with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** DOC101-11: Given: A localized rendition visually formats the correct underlying amount, but tagged output reads a table's values before row headings. Expected: Preserve canonical value and mark accessibility incomplete; valid PDF syntax is not conformance evidence. Supplemental module check: At src/accessibility/semantic_structure.rs, use an isolated fixture for this contract: Preserve named headings, logical groups and interactive semantics when supported by output profile. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
