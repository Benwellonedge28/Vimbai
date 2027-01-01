# Ownership

This file owns reader within the Ledger Services’ lifecycle boundary. Its planned source is named in the [owning master](../../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned placement: [pinned master](../../../LEDGER-SERVICES-DESIGN.md) at source line 682; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Filter history by live access and return immutable event lineage.

Reconciliation rule: Read-side history preserves original observed event edition and declared coverage rather than claiming current status from notes.

# Integration

```text
Authorized document transition and original owner proof
   ↓
Ledger Services lifecycle/reader
   ↓
Conditional document metadata and audit trail
```

# Scalability

No semantic limit is imposed on qualified lifecycle records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for scope, stable document revision, actor/approval reference, operation key and owner posting receipt. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

Historical named case `LS94-07` (NotRun), exact verified owner master line 12377; [owner master](../../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): Synthetic history contains E1 and E2 at old cut C1 while one later event at C2; old cut view retains E1,E2 only.

LS94-07 (NotRun), in the [owning master](../../../LEDGER-SERVICES-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

## As built, 2027-01-01

Built in `reader.rs`. The ledger kernel's own types are reused rather than made again.
