<!-- Organisation Record Binding; planned design only, no implementation claimed. -->

# Ownership

This file owns organisation record binding within the Database adapter’s scoping boundary. Its planned source is named in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/scoping/organisation/organisation_record_binding.rs` at line 1103.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Use record domain type and owning tenant scope together; reject implicit cross-scope relation.

# Integration

~~~text
Owner authority and scoped record request
   ↓
Organisation Record Binding
   ↓
Qualified store query or mutation
~~~

# Scalability

No semantic limit is imposed on qualified scoping records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for scope kind, tenant, Book, namespace, authority revision and decision reference. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

**Proposed; NotRun.** Given A valid Book key is reused under another tenant during scoped read, write or export. Expected: Refuse foreign scope and disclose no foreign record or relationship. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
