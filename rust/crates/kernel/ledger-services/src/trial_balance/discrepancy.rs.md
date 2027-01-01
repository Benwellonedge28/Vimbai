# Ownership

This file owns discrepancy within the Ledger Services’ trial_balance boundary. Its planned source is named in the [owning master](../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin.


Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 416; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Keep exact residual unchanged by threshold, including negative values.

Reconciliation rule: Residual amount retains exact sign and amount independently of classification.

# Integration

```text
Scoped eligible balances and snapshots
   ↓
Ledger Services trial_balance/discrepancy
   ↓
Trial balance and diagnostics
```

# Scalability

No semantic limit is imposed on qualified trial_balance records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for snapshot, cohort, opening and movement references, classification and exact residual. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

## LS94-04-local-trial-balance-discrepancy-rs

New local acceptance (NotRun): An exact residual USD -0.03 remains negative even when fixture threshold classifies it within tolerance.


Historical reference LS94-04 (NotRun) is unresolved at the exact pinned master; no named original case was found. The local case above is newly specified, not a claim the historical case was recovered. Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

## As built, 2027-01-01

Built in `discrepancy.rs`. The ledger kernel's own types are reused rather than made again.
