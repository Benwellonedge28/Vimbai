# Ownership

This file owns filters within the Ledger Services’ journal_read boundary. Its planned source is named in the [owning master](../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 328; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Apply authorized required and requested optional filters conjunctively; absence of latter does not remove scope.

Reconciliation rule: A read filter descriptor preserves declared selection and observed coverage as separate fields, without treating empty optional filter as a broader result claim.

# Integration

```text
Scoped journal selector and durable owner proof
   ↓
Ledger Services journal_read/filters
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

Historical named case `LS94-01` (NotRun), exact verified owner master line 12371; [owner master](../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): Two synthetic requested selections differ by optional date field presence; descriptors preserve explicit absence and actual observed coverage separately.

LS94-01 (NotRun), in the [owning master](../../LEDGER-SERVICES-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

## As built, 2027-01-01

Built in `filters.rs`. Tested by `a_missing_date_is_recorded_as_missing`. The ledger kernel's own types are reused rather than made again.
