# Ownership

This file owns the `indexing/mod` document contract for the scoped search adapter. Planned source: `rust/crates/platform/documents/src/indexing/mod.rs`, listed in the [pinned Documents design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md). This source is not implemented at the pinned commit.

Exact repository placement verified against [pinned master](../../VIMBAI-DOCUMENTS-DESIGN.md) line 861 for `rust/crates/platform/documents/src/indexing/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Expose derived search indexing without defining source authority or permissions.

Group qualification: Derived index state never grants access.

Reconciliation rule: Expose exactly metadata, full_text, relationships, permissions, updates and rebuild child interfaces as a catalogue of derived index records; the catalogue itself supplies neither current visibility evidence nor source authority.

Exact direct planned child contracts: `full_text.rs.md`, `metadata.rs.md`, `permissions.rs.md`, `rebuild.rs.md`, `relationships.rs.md`, `updates.rs.md`.

# Integration

```text
source edition, extraction evidence and current visibility
   ↓
rust/crates/platform/documents/src/indexing/mod.rs
   ↓
scoped search adapter
```

Logical roles: IndexedEdition, Generation, PermissionCut, SourceRef. These are contract roles, not existing signatures or data types at this pin.

# Scalability

No semantic limit is imposed on eligible scoped `indexing` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry IndexedEdition, Generation, PermissionCut, SourceRef with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

File-specific proposed acceptance (NotRun): Given six synthetic interface descriptors with one derived record marked generation G2 and source edition E1, the façade preserves both references separately and exposes six descriptors; it emits neither search rows nor a source-authority decision.

Case trace: [VIMBAI-DOCUMENTS-DESIGN.md](../../VIMBAI-DOCUMENTS-DESIGN.md) / DOC101-06.

[DOC101-06 acceptance](../../VIMBAI-DOCUMENTS-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.
