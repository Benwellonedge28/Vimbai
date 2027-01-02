# Ownership

This file owns verification within the Ledger Services’ balances boundary. Its planned source is named in the [owning master](../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin.


Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 397; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Delegate applicable invariants to owner and preserve incomplete input diagnosis.

Reconciliation rule: Preserve unresolved constituent reference as independent finding even when total matches expected value.

# Integration

```text
Compatible exact currency and movement evidence
   ↓
Ledger Services balances/verification
   ↓
Balance and reconciliation consumers
```

# Scalability

No semantic limit is imposed on qualified balances records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for scope, Money/currency, snapshot, sign convention and qualified source positions. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

## LS94-03-local-balances-verification-rs

New local acceptance (NotRun): Two synthetic groups have equal totals but one lacks required constituent identity; report incomplete verification.


Historical reference LS94-03 (NotRun) is unresolved at the exact pinned master; no named original case was found. The local case above is newly specified, not a claim the historical case was recovered. Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

## As built, 2027-01-01

Built in `verification.rs`. Tested by `a_control_with_members_missing_is_not_judged_and_a_change_from_nothing_known_is_unknown`. The ledger kernel's own types are reused rather than made again.
