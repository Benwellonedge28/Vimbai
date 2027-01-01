# Ownership

This file owns ledger reference within the Ledger Services’ ledger_read boundary. Its planned source is named in the [owning master](../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 353; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Pin Book and ledger identity from trusted context; no unqualified account name aliases.

Reconciliation rule: Ledger reference retains exact stable identity and observation revision without resolving by display label.

# Integration

```text
Qualified opening and movement cut
   ↓
Ledger Services ledger_read/ledger_reference
   ↓
Ledger view and period reporting
```

# Scalability

No semantic limit is imposed on qualified ledger_read records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for Book/account, opening cut, movement window, closing cut and coverage grade. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

Historical named case `LS94-02` (NotRun), exact verified owner master line 12372; [owner master](../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): Two ledger records use name General but IDs L1 and L2 differ; readback retains each stable identity independently.

LS94-02 (NotRun), in the [owning master](../../LEDGER-SERVICES-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

## As built, 2027-01-01

Built in `ledger_reference.rs`. Tested by `two_general_ledgers_of_two_books_are_two`. The ledger kernel's own types are reused rather than made again.
