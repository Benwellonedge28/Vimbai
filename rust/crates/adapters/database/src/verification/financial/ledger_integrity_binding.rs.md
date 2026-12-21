# Ownership

This file owns ledger integrity binding within the Database adapter’s verification boundary. Its planned source is named in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 3059; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Use authoritative Ledger Core evidence and keep backend test proof separate.

Reconciliation rule: Preserve independently supplied owner integrity observation and database record coverage as distinct evidence, without treating storage success as financial integrity.

# Integration

```text
Pinned capability, fixtures and observed receipts
   ↓
Database verification/ledger_integrity_binding
   ↓
Conformance gates and operator
```

# Scalability

No semantic limit is imposed on qualified verification records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for profile, cut, measured guarantees, cases and evidence disposition. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

Historical named case `DB93-08` (NotRun), exact verified owner master line 4683; [owner master](../../../DATABASE-DESIGN.md).

File-specific proposed acceptance (NotRun): Fixture storage record exists and owner evidence unavailable; report storage observed, ledger integrity unknown.

DB93-08 (NotRun), in the [owning master](../../../DATABASE-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.
