# Ownership

This file owns scope kind within the Database adapter’s scoping boundary. Its planned source is named in the [owning master](../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact repository placement verified against [pinned master](../../DATABASE-DESIGN.md) line 1084 for `rust/crates/adapters/database/src/scoping/scope_kind.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Represent personal, shared Book, organization, and reference scopes as different admitted resource families.

Reconciliation rule: Scope-kind catalogue distinguishes personal, shared, organisation and reference record families; an opaque Book key alone is not scope identity or authority, and unqualified family variants remain unsupported.

# Integration

```text
Owner authority and scoped record request
   ↓
Database scoping/scope_kind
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

File-specific proposed acceptance (NotRun): Construct four inert metadata scope descriptors sharing the same fixture Book label; preserve separate typed families and tenant references. Omitted scope kind is unresolved, without exposing source records or asserting authorization.

Case trace: [DATABASE-DESIGN.md](../../DATABASE-DESIGN.md) / DB93-03.

DB93-03 (NotRun), in the [owning master](../../DATABASE-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.
