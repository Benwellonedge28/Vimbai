# Ownership

This file owns derived balance within the Ledger Services’ balances boundary. Its planned source is named in the [owning master](../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin.


Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 395; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Expose derivation basis and authority grade; projection isn’t a ledger mutation.

Reconciliation rule: The derived value keeps its input references and independent qualification grade rather than making a posting claim.

# Integration

```text
Compatible exact currency and movement evidence
   ↓
Ledger Services balances/derived_balance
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

## LS94-03-local-balances-derived-balance-rs

New local acceptance (NotRun): Synthetic source entries sum to USD 15 with no independent receipt for projection itself; return derived USD 15 and no new posting record.


Historical reference LS94-03 (NotRun) is unresolved at the exact pinned master; no named original case was found. The local case above is newly specified, not a claim the historical case was recovered. Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

## As built, 2027-01-01

Built in `derived_balance.rs`. The ledger kernel's own types are reused rather than made again.
