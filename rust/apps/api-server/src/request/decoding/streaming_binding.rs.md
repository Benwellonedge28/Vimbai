# Ownership

This file owns the streaming binding contract for Api Server `request/decoding`. The planned target `src/request/decoding/streaming_binding.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 750.

Exact planned placement: [pinned master](../../../API-SERVER-DESIGN.md) at source line 750; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

API preserves exact supplied values and distinguishes omission, null, zero and invalid. Cursor, cache or delivery status may not widen current access. For streaming binding, pin permitted projection, revision and cursor or range. Transport and materialization statuses are not proof of receiver effect.

Reconciliation rule: Decoding observation preserves accepted representation and incomplete stream status as separate fields; no domain record is inferred from parsed bytes.

# Integration

```text
typed request envelope and authorized owner query response
   ↓
streaming binding
   ↓
read projection and controlled client continuation
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible streaming binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidEnvelope`, `CursorScopeMismatch`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_edition`, `scope_ref`, `projection_revision`, `presence_kind`, `cursor_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic local stream contains two complete input descriptors and one incomplete descriptor; display accepted representation and incomplete item, no posting outcome.

Apply [A03](../../../API-SERVER-ACCEPTANCE-175.md#a03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
