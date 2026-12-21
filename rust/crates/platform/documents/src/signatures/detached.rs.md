# Ownership

This file owns the `signatures/detached` document contract for the qualified document evidence reader. Planned source: `rust/crates/platform/documents/src/signatures/detached.rs`, listed in the [pinned Documents design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md). This source is not implemented at the pinned commit.

Exact repository placement verified against [pinned master](../../VIMBAI-DOCUMENTS-DESIGN.md) line 806 for `rust/crates/platform/documents/src/signatures/detached.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Resolve detached evidence to its exact authorized artifact through approved provider; a filename association isn't proof.

Group qualification: Verify every required applicable signer on the same edition.

Reconciliation rule: Preserve the supplied detached evidence reference and independently supplied artifact edition and association status; display-name coincidence is not an independently qualified association.

# Integration

```text
approved signing-provider outcome and intended edition
   ↓
rust/crates/platform/documents/src/signatures/detached.rs
   ↓
qualified document evidence reader
```

Logical roles: ArtifactEdition, SignerRef, RequiredSlots, ProviderOutcome. These are contract roles, not existing signatures or data types at this pin.

# Scalability

No semantic limit is imposed on eligible scoped `signatures` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry ArtifactEdition, SignerRef, RequiredSlots, ProviderOutcome with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic detached-evidence descriptors have the same display name but refer to E1 and E2, with the second supplied association status Unknown; preserve both descriptions and Unknown without inspecting artifact bytes or performing cryptographic operations.

Case trace: [VIMBAI-DOCUMENTS-DESIGN.md](../../VIMBAI-DOCUMENTS-DESIGN.md) / DOC101-05.

[DOC101-05 acceptance](../../VIMBAI-DOCUMENTS-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.
