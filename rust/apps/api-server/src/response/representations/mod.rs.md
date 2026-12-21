# Ownership

This file owns the response / representations module surface contract for Api Server `response/representations`. The planned target `src/response/representations/mod.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 779.

Exact repository placement verified against pinned master line 779; planned design only, not implementation evidence.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

API preserves exact supplied values and distinguishes omission, null, zero and invalid. Cursor, cache or delivery status may not widen current access. Expose only mapped local interfaces: `binary.rs`, `collection.rs`, `json.rs`, `paginated.rs`, `problem_details.rs`, `streaming.rs`. Imports perform no work and confer no authority.

Reconciliation rule: Retain distinction between full collection, bounded page, binary and incomplete stream, as represented by owner evidence.

# Integration

```text
typed request envelope and authorized owner query response
   ↓
response / representations module surface
   ↓
read projection and controlled client continuation
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible response / representations module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidEnvelope`, `CursorScopeMismatch`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_edition`, `scope_ref`, `projection_revision`, `presence_kind`, `cursor_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A page and stream each contain three rows but only one has full-completion evidence; preserve distinct completeness states.

Apply [A03](../../../API-SERVER-ACCEPTANCE-175.md#a03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
