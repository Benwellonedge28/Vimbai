# Ownership

This file owns as effective at within the Ledger Services’ temporal boundary. Its planned source is named in the [owning master](../../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned placement: [pinned master](../../../LEDGER-SERVICES-DESIGN.md) at source line 648; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Select exact effective date under named recording cut and report both.

Reconciliation rule: Effective selection retains explicit knowledge cut and excludes later-observed changes for earlier views.

# Integration

```text
Explicit effective window and recording cut
   ↓
Ledger Services temporal/as_effective_at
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

Historical named case `LS94-06` (NotRun), exact verified owner master line 12376; [owner master](../../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): Record effective day 2 and recorded day 6; query as known day 4 absent, day 7 present.

LS94-06 (NotRun), in the [owning master](../../../LEDGER-SERVICES-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

## As built, 2027-01-01

Built in `as_effective_at.rs`. The ledger kernel's own types are reused rather than made again.
