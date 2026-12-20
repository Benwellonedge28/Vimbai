<!-- Record Export; planned design only, no implementation claimed. -->

# Ownership

This file owns record export within the Database adapter’s portability boundary. Its planned source is named in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/portability/export/record_export.rs` at line 2808.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Emit scoped immutable identities with original revision lineage and exact values.

# Integration

~~~text
Authorized stable snapshot and migration contract
   ↓
Record Export
   ↓
Verifying staged target
~~~

# Scalability

No semantic limit is imposed on qualified portability records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for export/import identity, manifest, source cut, endpoint mapping and activation receipt. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

**Proposed; NotRun.** Given Imported data matches record counts but assigns one journal line to the wrong stable account. Expected: Reject activation and keep current store untouched; report exact linkage discrepancy. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
