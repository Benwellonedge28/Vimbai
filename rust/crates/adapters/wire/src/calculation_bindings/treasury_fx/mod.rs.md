# Ownership

This file owns the calculation bindings / treasury fx module surface contract for Wire `calculation_bindings/treasury_fx`. The planned target `src/calculation_bindings/treasury_fx/mod.rs` appears in the [pinned master](../../../WIRE-DESIGN.md) at source line 1167.

Exact repository placement verified against [pinned master](../../../WIRE-DESIGN.md) line 1167 for `rust/crates/adapters/wire/src/calculation_bindings/treasury_fx/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting.

# Invariants

Round-trip exact value, currency, scale and presence; null, missing, unknown and zero are distinct. Receipt references require owner verification, not a wire success status. Expose only the mapped local interfaces: `payment_optimization.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Expose payment_optimization as the sole direct child descriptor; distinguish a calculation-result representation catalogue from calculation execution and owner posting evidence.

Exact direct planned child contracts: `payment_optimization.rs.md`.

# Integration

```text
exact Common types and approved owner evidence
   ↓
calculation bindings / treasury fx module surface
   ↓
financial representation and validated readers
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible calculation bindings / treasury fx module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PrecisionUnsupported`, `UnitMismatch`, `ReceiptUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `exact_decimal`, `currency`, `quantity_unit`, `presence_kind`, `posting_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Inspect an inert catalogue with its one payment_optimization child and a versioned supplied result lacking any owner receipt reference; catalogue readback preserves one child and absent receipt, and creates no calculation or posting.

Case trace: [w02](../../../WIRE-ACCEPTANCE-173.md#w02).

Apply [W02](../../../WIRE-ACCEPTANCE-173.md#w02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
