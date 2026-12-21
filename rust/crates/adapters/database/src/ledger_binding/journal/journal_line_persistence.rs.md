# Ownership

This file owns journal line persistence within the Database adapter’s ledger_binding boundary. Its planned source is named in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 1490; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Preserve line cardinality, account reference, exact amount and order; do not silently omit zero or reorder meaningful positions.

Reconciliation rule: Journal line observation retains parent journal ID and independent line identity; aggregate equality cannot prove line completeness.

# Integration

```text
Ledger owner validated operation
   ↓
Database ledger_binding/journal_line_persistence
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

File-specific proposed acceptance (NotRun): Expected lines L1/L2; observed L1/L3 with equal amounts; report missing L2 and extra L3.

DB93-02 (NotRun), in the [owning master](../../../DATABASE-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.
