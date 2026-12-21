# Ownership

This file owns ledger checkpoint binding within the Database adapter’s ledger_binding boundary. Its planned source is named in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 1515; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Tie cut to exact Book, sequence, tip and commitment grade; no guess from maximum observed record.

Reconciliation rule: Ledger checkpoint descriptor preserves exact source cut identity and observed storage readback grade separately from financial result.

# Integration

```text
Ledger owner validated operation
   ↓
Database ledger_binding/ledger_checkpoint_binding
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

File-specific proposed acceptance (NotRun): Fake source C1 and observed C2 with matching totals; report mismatch and no integrity claim.

DB93-02 (NotRun), in the [owning master](../../../DATABASE-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.
