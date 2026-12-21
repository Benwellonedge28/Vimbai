# Ownership

This file owns the passenger binding contract for Wire `operational_bindings/transport`. The planned target `src/operational_bindings/transport/passenger_binding.rs` appears in the [pinned master](../../../WIRE-DESIGN.md) at source line 2236.

Exact owning design pin: [rust/crates/adapters/wire/WIRE-DESIGN.md:2236](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/wire/WIRE-DESIGN.md#L2236).

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting.

# Invariants

Separate received, accepted, durable storage, owner application and posting. Retry ownership belongs to owning service; deterministic wire response preserves unresolved status. For passenger binding, bind the operational bindings / transport record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

**File-specific invariant:** Preserve transport-owned opaque passenger-record reference, supplied edition and independently supplied service observation without real identity, trip location or access information.

# Integration

```text
owned operation evidence and qualified typed response
   ↓
passenger binding
   ↓
request lifecycle and authorized readers
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible passenger binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EffectUnknown`, `EditionStale`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `scope_ref`, `state_kind`, `owner_effect_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [W04](../../../WIRE-ACCEPTANCE-173.md#w04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Use two fictitious passenger record IDs associated with distinct dummy service references and supplied observations Unknown versus NotRun; readback preserves distinct IDs and outcomes without tracking anyone or scheduling transport.

Original acceptance trace: `rust/crates/adapters/wire/WIRE-ACCEPTANCE-173.md#w04`. This is design qualification only; execution and owner acceptance remain NotRun.
