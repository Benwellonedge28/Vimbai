# Ownership

This file owns balance basis within the Ledger Services’ balances boundary. Its planned source is named in the [owning master](../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin.


Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 381; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Record account sign convention, currency and whether balance is opening, closing or movement.

Reconciliation rule: A movement result cannot be compared to an opening result merely because amounts equal.

# Integration

```text
Compatible exact currency and movement evidence
   ↓
Ledger Services balances/balance_basis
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

## LS94-03-local-balances-balance-basis-rs

New local acceptance (NotRun): Two synthetic outputs both USD 10 differ in basis; direct same-basis comparison reports incompatibility.


Historical reference LS94-03 (NotRun) is unresolved at the exact pinned master; no named original case was found. The local case above is newly specified, not a claim the historical case was recovered. Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

## As built, 2027-01-01

Built in `balance_basis.rs`. The ledger kernel's own types are reused rather than made again.
