<!-- Opening Trial Balance; planned design only, no implementation claimed. -->

# Ownership

This file owns opening trial balance within the Ledger Services’ trial_balance boundary. Its planned source is named in the [owning master](../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/trial_balance/opening_trial_balance.rs` at line 409.

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Require compatible opening cut across rows or return incomplete cohort.

# Integration

~~~text
Scoped eligible balances and snapshots
   ↓
Opening Trial Balance
   ↓
Trial balance and diagnostics
~~~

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

**Proposed; NotRun.** Given A selected dimension shows debit USD 80 and credit USD 70. Expected: Return limited-scope exact USD 10 residual; do not assert the full ledger is unbalanced. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.

## As built, 2027-01-01

Built in `opening_trial_balance.rs`. The ledger kernel's own types are reused rather than made again.
