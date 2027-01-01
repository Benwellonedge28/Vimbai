<!-- Dimension Balance; planned design only, no implementation claimed. -->

# Ownership

This file owns dimension balance within the Ledger Services’ balances boundary. Its planned source is named in the [owning master](../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/balances/dimension_balance.rs` at line 391.

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Aggregate only declared eligible dimension, preserving unallocated and unknown separately.

# Integration

~~~text
Compatible exact currency and movement evidence
   ↓
Dimension Balance
   ↓
Balance and reconciliation consumers
~~~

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

**Proposed; NotRun.** Given A missing opening balance is followed by exact USD 30 of movement, while another account has an observed zero opening. Expected: First closing remains unknown; second is USD 30 on compatible basis. Cross-currency movements remain separate. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.

## As built, 2027-01-01

Built in `dimension_balance.rs`. Tested by `lines_with_no_department_are_their_own_group`. The ledger kernel's own types are reused rather than made again.
