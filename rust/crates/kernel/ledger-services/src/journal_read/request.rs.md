# Ownership

This file owns request within the Ledger Services’ journal_read boundary. Its planned source is named in the [owning master](../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 320; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Require authorized Book, selection and requested evidence grade before opening a read. Name effective and recorded bounds independently.

Reconciliation rule: Journal read request metadata preserves explicit selection and independently supplied recorded cutoff.

# Integration

```text
Scoped journal selector and durable owner proof
   ↓
Ledger Services journal_read/request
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

File-specific proposed acceptance (NotRun): Two synthetic requests share selector J but cut C1 and C2; persisted descriptions remain distinct.

LS94-01 (NotRun), in the [owning master](../../LEDGER-SERVICES-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

## As built, 2027-01-01

Built in `request.rs`. Tested by `one_selector_at_two_cuts_is_two_requests`. The ledger kernel's own types are reused rather than made again.
