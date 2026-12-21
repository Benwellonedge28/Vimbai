# Ownership

This file owns organisation scope within the Database adapter’s scoping boundary. Its planned source is named in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact repository placement verified against [pinned master](../../../DATABASE-DESIGN.md) line 1101 for `rust/crates/adapters/database/src/scoping/organisation/organisation_scope.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Validate active organization authority and Book association for protected storage operations.

Reconciliation rule: Organization scope metadata keeps declared organization identity and Book association edition distinct from external authority qualification.

# Integration

```text
Owner authority and scoped record request
   ↓
Database scoping/organisation_scope
   ↓
Qualified store query or mutation
```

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

File-specific proposed acceptance (NotRun): Two synthetic scope descriptors have the same display organization label but differing edition IDs; one lacks qualification reference. Preserve unqualified status and no content access.

Case trace: [DATABASE-DESIGN.md](../../../DATABASE-DESIGN.md) / DB93-03.

DB93-03 (NotRun), in the [owning master](../../../DATABASE-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.
