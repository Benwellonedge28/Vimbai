# Ownership

This file owns duplicate reversal guard within the Database adapter’s ledger_binding boundary. Its planned source is named in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 1508; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Resolve original reversal request or enforce relevant uniqueness without blocking distinct owner-authorized corrections.

Reconciliation rule: Correction evidence view distinguishes repeated owner receipts for one reversal observation from a distinct correction, without creating effects.

# Integration

```text
Ledger owner validated operation
   ↓
Database ledger_binding/duplicate_reversal_guard
   ↓
Storage commitment and ledger owner lookup
```

# Scalability

No semantic limit is imposed on qualified ledger_binding records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for Book, original journal operation, expected tip, accepted proof and persistence reference. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

Historical named case `DB93-02` (NotRun), exact verified owner master line 4677; [owner master](../../../DATABASE-DESIGN.md).

File-specific proposed acceptance (NotRun): Fake original J and repeated reversal receipt R appear twice; report one observed reversal receipt and original unchanged.

DB93-02 (NotRun), in the [owning master](../../../DATABASE-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.
