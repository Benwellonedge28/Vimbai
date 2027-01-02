# Ownership

This file owns by transaction within the Ledger Services’ journal_read boundary. Its planned source is named in the [owning master](../../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned placement: [pinned master](../../../LEDGER-SERVICES-DESIGN.md) at source line 335; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Follow stable owner transaction linkage; do not identify independent transactions by equal value.

Reconciliation rule: A journal read via transaction relationship retains the original transaction identity, not equal amount matching.

# Integration

```text
Scoped journal selector and durable owner proof
   ↓
Ledger Services journal_read/by_transaction
   ↓
Authorized journal views
```

# Scalability

No semantic limit is imposed on qualified journal_read records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for Book, journal and line IDs, permission scope, verified cut and disclosure grade. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

Historical named case `LS94-01` (NotRun), exact verified owner master line 12371; [owner master](../../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): Fixture J1 links transaction T1 and J2 links T2, both amount USD 10; T1 relationship view returns J1 only.

LS94-01 (NotRun), in the [owning master](../../../LEDGER-SERVICES-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

## As built, 2027-01-01

Built in `by_transaction.rs`. Tested by `two_transactions_of_ten_dollars_each_keep_their_own_entries`. The ledger kernel's own types are reused rather than made again.
