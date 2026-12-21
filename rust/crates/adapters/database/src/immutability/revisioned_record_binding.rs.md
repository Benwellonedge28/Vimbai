<!-- Revisioned Record Binding; planned design only, no implementation claimed. -->

# Ownership

This file owns revisioned record binding within the Database adapter’s immutability boundary. Its planned source is named in the [owning master](../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/immutability/revisioned_record_binding.rs` at line 1603.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Advance through conditional expected revision; retain recorded history and exact lineage.

# Integration

~~~text
Owner-qualified commitment and revision request
   ↓
Revisioned Record Binding
   ↓
Durable guarded record write
~~~

# Scalability

No semantic limit is imposed on qualified immutability records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for original record, revision lineage, operation scope, retention policy and owner decision. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

**Proposed; NotRun.** Given Generic update attempts to overwrite a committed journal, then a proper correction is authorized. Expected: Refuse overwrite, preserve original bytes and append independently committed linked correction. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
