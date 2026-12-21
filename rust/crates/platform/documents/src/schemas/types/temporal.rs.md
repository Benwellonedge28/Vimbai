<!-- Schemas / temporal; planned design only, no implementation claimed. -->

# Ownership

This file owns the `schemas/types/temporal` document contract for the qualified document validator. Planned source: `rust/crates/platform/documents/src/schemas/types/temporal.rs`, listed in the [pinned Documents design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md). This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities. No protected effect is executed here.

# Invariants

Distinguish calendar date, recording instant and time zone; reject ambiguous local instant when instant is required. Group qualification: Exact source meaning and unavailable fields stay distinct. Metadata is not content verification, publication, or financial evidence; preserve the exact immutable edition.

# Integration

~~~text
approved inputs and versioned schema
   ↓
Schemas / temporal
   ↓
qualified document validator
~~~

# Scalability

No semantic limit is imposed on eligible scoped `schemas/types` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry TypedField, SchemaEdition, Scope, ValidationResult with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** DOC101-01: Given: Export a typed exact amount and documents with absent, null, withheld and explicit zero fields. Expected: Exact decimal round-trips; each field state remains distinct and unsupported required meaning prevents qualification. Supplemental module check: At src/schemas/types/temporal.rs, use an isolated fixture for this contract: Distinguish calendar date, recording instant and time zone; reject ambiguous local instant when instant is required. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
