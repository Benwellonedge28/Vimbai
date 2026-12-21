# Ownership

This file owns the response mapping contract for Wire `calculation_bindings/performance_measures`. The planned target `src/calculation_bindings/performance_measures/response_mapping.rs` appears in the [pinned master](../../../WIRE-DESIGN.md) at source line 1125.

Exact planned placement: [pinned master](../../../WIRE-DESIGN.md) at source line 1125; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting.

# Invariants

Round-trip exact value, currency, scale and presence; null, missing, unknown and zero are distinct. Receipt references require owner verification, not a wire success status. For response mapping, distinguish proposed, scoped, qualified and applied states. Require independently owned evidence for effects, not a transport or predictor label.

Reconciliation rule: Performance DTO conversion preserves measure identifier, exact supplied value and observed/unavailable status separately.

# Integration

```text
exact Common types and approved owner evidence
   ↓
response mapping
   ↓
financial representation and validated readers
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible response mapping work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PrecisionUnsupported`, `UnitMismatch`, `ReceiptUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `exact_decimal`, `currency`, `quantity_unit`, `presence_kind`, `posting_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Roundtrip fictional measure M1 with supplied value zero and M2 unavailable; verify zero and unavailable remain distinct.

Apply [W02](../../../WIRE-ACCEPTANCE-173.md#w02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
