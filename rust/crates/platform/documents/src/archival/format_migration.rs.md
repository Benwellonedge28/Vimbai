<!-- Archival / format migration; planned design only, no implementation claimed. -->

# Ownership

This file owns the `archival/format_migration` document contract for the authorized restore reviewer. Planned source: `rust/crates/platform/documents/src/archival/format_migration.rs`, listed in the [pinned Documents design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md). This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities. No protected effect is executed here.

# Invariants

Record transformation profile and compare essential semantics, references and visual/structural coverage. Group qualification: Readable bytes and matching member counts do not establish restore equivalence. Metadata is not content verification, publication, or financial evidence; preserve the exact immutable edition.

# Integration

~~~text
immutable source and verified staged package members
   ↓
Archival / format migration
   ↓
authorized restore reviewer
~~~

# Scalability

No semantic limit is imposed on eligible scoped `archival` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry PackageId, SourceEdition, MemberSet, RecoveryGrade with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** DOC101-08: Given: A portable restore has the expected number of members and valid observed bytes, but an attachment points to another document edition. Expected: Fail exact lineage equivalence; keep stage isolated and serving originals untouched. Supplemental module check: At src/archival/format_migration.rs, use an isolated fixture for this contract: Record transformation profile and compare essential semantics, references and visual/structural coverage. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
