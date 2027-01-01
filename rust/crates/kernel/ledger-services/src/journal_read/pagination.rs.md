# Ownership

This file owns pagination within the Ledger Services’ journal_read boundary. Its planned source is named in the [owning master](../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 330; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Bind continuation to exact Book, snapshot and filter; revoke access between pages when required.

Reconciliation rule: A read page descriptor retains its observed ordering boundary and requested snapshot separately.

# Integration

```text
Scoped journal selector and durable owner proof
   ↓
Ledger Services journal_read/pagination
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

File-specific proposed acceptance (NotRun): A first page at snapshot S1 observes keys A,B while requested continuation snapshot S2 differs; return original page metadata S1 and mismatch.

LS94-01 (NotRun), in the [owning master](../../LEDGER-SERVICES-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

## As built, 2027-01-01

Built in `pagination.rs`. Tested by `a_cursor_brought_to_another_snapshot_is_refused_and_pages_do_not_overlap`. The ledger kernel's own types are reused rather than made again.
