# Ownership

This file owns ordering within the Ledger Services’ history boundary. Its planned source is named in the [owning master](../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin.


Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 618; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Prefer ledger order and then scope-stable tie-breaks independent of retrieval order.

Reconciliation rule: Equal effective dates are ordered by immutable source sequence rather than arbitrary retrieval order.

# Integration

```text
Immutable historical record references
   ↓
Ledger Services history/ordering
   ↓
Authorized read-only trace
```

# Scalability

No semantic limit is imposed on qualified history records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for immutable scope, historical revision, recorded cut, sequence and stable references. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

## LS94-05-local-history-ordering-rs

New local acceptance (NotRun): Retrieve source sequences 2 then 1 with identical date; output order 1,2 on repeated read.


Historical reference LS94-05 (NotRun) is unresolved at the exact pinned master; no named original case was found. The local case above is newly specified, not a claim the historical case was recovered. Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

## As built, 2027-01-01

Built in `ordering.rs`. The ledger kernel's own types are reused rather than made again.
