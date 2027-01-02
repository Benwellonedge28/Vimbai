# Ownership

This file owns streaming within the Ledger Services’ journal_read boundary. Its planned source is named in the [owning master](../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin.


Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 331; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Stream native bounded pages and return last verified cut on interruption without claiming completeness.

Reconciliation rule: Stream end status may be incomplete while delivered rows remain valid observations.

# Integration

```text
Scoped journal selector and durable owner proof
   ↓
Ledger Services journal_read/streaming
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

## LS94-01-local-journal-read-streaming-rs

New local acceptance (NotRun): Interrupt after page one of three; return page one, last observed cut and explicit incomplete state.


Historical reference LS94-01 (NotRun) is unresolved at the exact pinned master; no named original case was found. The local case above is newly specified, not a claim the historical case was recovered. Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

## As built, 2027-01-01

Built in `streaming.rs`. Tested by `a_read_stopped_by_its_budget_says_how_far_it_got`. The ledger kernel's own types are reused rather than made again.
