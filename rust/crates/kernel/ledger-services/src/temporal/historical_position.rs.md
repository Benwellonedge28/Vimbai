# Ownership

This file owns historical position within the Ledger Services’ temporal boundary. Its planned source is named in the [owning master](../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin.


Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 639; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Read canonical state at available cut and mark missing evidence rather than sourcing present figures.

Reconciliation rule: Unavailable historical source cannot be replaced by current balance, even if same amount.

# Integration

```text
Explicit effective window and recording cut
   ↓
Ledger Services temporal/historical_position
   ↓
Historical financial projection
```

# Scalability

No semantic limit is imposed on qualified temporal records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for effective bounds, recorded cutoff, owner receipt and historical reference policy. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

## LS94-06-local-temporal-historical-position-rs

New local acceptance (NotRun): Only current position USD 10 is available while historical cut requested; return historical unavailable not USD 10.


Historical reference LS94-06 (NotRun) is unresolved at the exact pinned master; no named original case was found. The local case above is newly specified, not a claim the historical case was recovered. Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

## As built, 2027-01-01

Built in `historical_position.rs`. The ledger kernel's own types are reused rather than made again.
