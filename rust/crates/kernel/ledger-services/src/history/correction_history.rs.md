# Ownership

This file owns correction history within the Ledger Services’ history boundary. Its planned source is named in the [owning master](../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin.


Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 613; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Keep original, reversing and replacement references; correction does not erase original.

Reconciliation rule: Correction references are additional historical records and cannot replace original effect identity.

# Integration

```text
Immutable historical record references
   ↓
Ledger Services history/correction_history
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

## LS94-05-local-history-correction-history-rs

New local acceptance (NotRun): An original J1 and correction C1 linked to J1 are both visible in history; the original J1 remains unchanged.


Historical reference LS94-05 (NotRun) is unresolved at the exact pinned master; no named original case was found. The local case above is newly specified, not a claim the historical case was recovered. Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

## As built, 2027-01-01

Built in `correction_history.rs`. The ledger kernel's own types are reused rather than made again.
