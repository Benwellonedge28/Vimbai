# Ownership

This file owns read scope guard within the Database adapter’s scoping boundary. Its planned source is named in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact owning design pin: [rust/crates/adapters/database/DATABASE-DESIGN.md:1112](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/database/DATABASE-DESIGN.md#L1112).

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Apply scope to source and returned relationships even for cache hit or cursor continuation.

**File-specific invariant:** Read-scope evidence summary records selection scope and separately verified result-scope observation; a cursor label cannot confer authority to another scope.

# Integration

```text
Owner authority and scoped record request
   ↓
Database scoping/read_scope_guard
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

DB93-03 (NotRun), in the [owning master](../../../DATABASE-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

**File-specific proposed acceptance (NotRun):** Two synthetic cursor descriptors share a display label but only one has a matching external scope reference. Unqualified scope summary exposes no object or relationship presence; no read.

Original acceptance trace: `DB93-03`. This is design qualification only; execution and owner acceptance remain NotRun.
