# Ownership

This file owns the request / extractors module surface contract for Api Server `request/extractors`. The planned target `src/request/extractors/mod.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 734.

Exact planned placement: [pinned master](../../../API-SERVER-DESIGN.md) at source line 734; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

API preserves exact supplied values and distinguishes omission, null, zero and invalid. Cursor, cache or delivery status may not widen current access. Expose only mapped local interfaces: `operation_identity.rs`, `typed_body.rs`, `typed_path.rs`, `typed_query.rs`, `verified_actor.rs`, `verified_authority.rs`, `verified_book.rs`, `verified_organisation.rs`. Imports perform no work and confer no authority.

Reconciliation rule: Extractor facade returns distinct scoped observations and does not treat a complete request representation as authority or commitment. Direct child contracts: `operation_identity.rs`, `typed_body.rs`, `typed_path.rs`, `typed_query.rs`, `verified_actor.rs`, `verified_authority.rs`, `verified_book.rs`, `verified_organisation.rs`.

# Integration

```text
typed request envelope and authorized owner query response
   ↓
request / extractors module surface
   ↓
read projection and controlled client continuation
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible request / extractors module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidEnvelope`, `CursorScopeMismatch`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_edition`, `scope_ref`, `projection_revision`, `presence_kind`, `cursor_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic request includes Book B, actor A, operation O and absent owner decision; preserve separate metadata without reporting committed result.

Apply [A03](../../../API-SERVER-ACCEPTANCE-175.md#a03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
