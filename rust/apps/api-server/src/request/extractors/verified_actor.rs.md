# Ownership

This file owns the verified actor contract for Api Server `request/extractors`. The planned target `src/request/extractors/verified_actor.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 735.

Exact planned placement: [pinned master](../../../API-SERVER-DESIGN.md) at source line 735; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

API preserves exact supplied values and distinguishes omission, null, zero and invalid. Cursor, cache or delivery status may not widen current access. For verified actor, validate the applicable request / extractors interface against its edition and scope. Separate requests, qualified outcomes and unknown response states.

Reconciliation rule: An actor descriptor contains the supplied stable reference and observed grade; a display label cannot substitute for owner evidence.

# Integration

```text
typed request envelope and authorized owner query response
   ↓
verified actor
   ↓
read projection and controlled client continuation
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible verified actor work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidEnvelope`, `CursorScopeMismatch`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_edition`, `scope_ref`, `projection_revision`, `presence_kind`, `cursor_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic actor records share display label and different stable IDs; preserve IDs and grade without creating access.

Apply [A03](../../../API-SERVER-ACCEPTANCE-175.md#a03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
