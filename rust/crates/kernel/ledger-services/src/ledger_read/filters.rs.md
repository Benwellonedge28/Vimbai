# Ownership

This file owns filters within the Ledger Services’ ledger_read boundary. Its planned source is named in the [owning master](../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 364; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Keep permission constraints outside user-selected filters and never widen access on unsupported predicate.

Reconciliation rule: Ledger query descriptors retain requested selector kinds and independently observed result coverage rather than assuming comparable full population.

# Integration

```text
Qualified opening and movement cut
   ↓
Ledger Services ledger_read/filters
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

File-specific proposed acceptance (NotRun): A read descriptor includes account A and interval P; returned observation describes narrower interval; show requested and observed selections distinctly.

LS94-02 (NotRun), in the [owning master](../../LEDGER-SERVICES-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

## As built, 2027-01-01

Built in `filters.rs`. Tested by `a_narrower_read_keeps_what_was_asked_beside_what_was_covered`. The ledger kernel's own types are reused rather than made again.
