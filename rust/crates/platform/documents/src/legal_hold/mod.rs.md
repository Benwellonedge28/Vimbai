# Ownership

This file owns the `legal_hold/mod` document contract for the irreversible disposal guard. Planned source: `rust/crates/platform/documents/src/legal_hold/mod.rs`, listed in the [pinned Documents design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md). This source is not implemented at the pinned commit.

Exact repository placement verified against [pinned master](../../VIMBAI-DOCUMENTS-DESIGN.md) line 903 for `rust/crates/platform/documents/src/legal_hold/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Expose retention hold evidence and effect boundaries; don't determine applicable law.

Group qualification: Unknown current hold status blocks disposal.

Reconciliation rule: Expose only hold, scope, activation, release and enforcement descriptors as distinct owner-supplied observations; absent release evidence never means a released hold.

Exact direct planned child contracts: `activation.rs.md`, `enforcement.rs.md`, `hold.rs.md`, `release.rs.md`, `scope.rs.md`.

# Integration

```text
owner-issued hold or release and exact applicability
   ↓
rust/crates/platform/documents/src/legal_hold/mod.rs
   ↓
irreversible disposal guard
```

Logical roles: HoldEdition, ScopedSelection, AuthorityDecision, EffectiveWindow. These are contract roles, not existing signatures or data types at this pin.

# Scalability

No semantic limit is imposed on eligible scoped `legal_hold` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry HoldEdition, ScopedSelection, AuthorityDecision, EffectiveWindow with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

File-specific proposed acceptance (NotRun): A synthetic catalogue contains five descriptor entries with activation supplied Observed and release Unknown; preserve both observations without applying or releasing any hold or making a legal determination.

Case trace: [VIMBAI-DOCUMENTS-DESIGN.md](../../VIMBAI-DOCUMENTS-DESIGN.md) / DOC101-07.

[DOC101-07 acceptance](../../VIMBAI-DOCUMENTS-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.
