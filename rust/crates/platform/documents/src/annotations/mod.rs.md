# Ownership

This file owns the `annotations/mod` document contract for the document review reader. Planned source: `rust/crates/platform/documents/src/annotations/mod.rs`, listed in the [pinned Documents design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md). This source is not implemented at the pinned commit.

Exact repository placement verified against pinned master line 772; planned design only, not implementation evidence.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Expose scope-checked annotations separately from document source, approval and publication.

Group qualification: Notes and resolution are not approval or a change to document contents.

Reconciliation rule: Expose exact annotation, anchors and thread descriptors, retain original target revision. Direct verified child set: annotation.rs, comments.rs, highlights.rs, anchors.rs, threads.rs, resolution.rs, visibility.rs.

# Integration

```text
scoped annotated edition and current access
   ↓
rust/crates/platform/documents/src/annotations/mod.rs
   ↓
document review reader
```

Logical roles: AnnotationId, EditionAnchor, ThreadVisibility, Resolution. These are contract roles, not existing signatures or data types at this pin.

# Scalability

No semantic limit is imposed on eligible scoped `annotations` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry AnnotationId, EditionAnchor, ThreadVisibility, Resolution with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

File-specific proposed acceptance (NotRun): Note anchored to edition A cannot silently move to edition B with changed paragraph; preserve original anchor.

[DOC101-04 acceptance](../../VIMBAI-DOCUMENTS-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.
