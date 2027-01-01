# Ownership

This file owns query within the Ledger Services’ temporal boundary. Its planned source is named in the [owning master](../../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned placement: [pinned master](../../../LEDGER-SERVICES-DESIGN.md) at source line 644; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Apply recorded visibility and effective window in that order without losing trace.

Reconciliation rule: Request descriptor retains recorded cutoff and effective interval independently.

# Integration

```text
Explicit effective window and recording cut
   ↓
Ledger Services temporal/query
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

File-specific proposed acceptance (NotRun): Round-trip effective interval 1–4 and recorded cutoff 9; verify both remain present.

LS94-06 (NotRun), in the [owning master](../../../LEDGER-SERVICES-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

## As built, 2027-01-01

Built in `query.rs`. Tested by `an_entry_dated_back_is_not_seen_before_it_was_recorded`. The ledger kernel's own types are reused rather than made again.
