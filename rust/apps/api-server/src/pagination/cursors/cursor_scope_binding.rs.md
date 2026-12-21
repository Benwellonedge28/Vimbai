# Ownership

This file owns the cursor scope binding contract for Api Server `pagination/cursors`. The planned target `src/pagination/cursors/cursor_scope_binding.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 3501.

Exact repository placement verified against [pinned master](../../../API-SERVER-DESIGN.md) line 3501 for `rust/apps/api-server/src/pagination/cursors/cursor_scope_binding.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

API preserves exact supplied values and distinguishes omission, null, zero and invalid. Cursor, cache or delivery status may not widen current access. For cursor scope binding, use only current verified scoped evidence. Omit unauthorized content and metadata; a cached decision or response carries no fresh authority.

Reconciliation rule: Preserve synthetic cursor descriptor scope reference, evidence edition and owner-supplied scope disposition as separate metadata facts; descriptor presence conveys no authority.

# Integration

```text
typed request envelope and authorized owner query response
   ↓
cursor scope binding
   ↓
read projection and controlled client continuation
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible cursor scope binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidEnvelope`, `CursorScopeMismatch`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_edition`, `scope_ref`, `projection_revision`, `presence_kind`, `cursor_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read two supplied inert descriptors with reference C but owner scopes S1 and S2; the model retains each scope and marks the given mismatch as a record rather than treating them as interchangeable continuations; no scope decision is made.

Case trace: [a03](../../../API-SERVER-ACCEPTANCE-175.md#a03).

Apply [A03](../../../API-SERVER-ACCEPTANCE-175.md#a03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
