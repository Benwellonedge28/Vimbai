# Ownership

This file owns atomicity verification within the Database adapter’s verification boundary. Its planned source is named in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 3050; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Interrupt write between entry, lines and links; no partial ledger result before commitment.

Reconciliation rule: Transaction conformance record preserves observed scoped result set and incomplete coverage independently of the claimed transaction label.

# Integration

```text
Pinned capability, fixtures and observed receipts
   ↓
Database verification/atomicity_verification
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

File-specific proposed acceptance (NotRun): Fake outcome lists one accepted effect and one unknown observation; atomicity remains not qualified rather than complete.

DB93-08 (NotRun), in the [owning master](../../../DATABASE-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.
