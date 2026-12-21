# Ownership

This file owns the compatibility contract for Wire `calculation_bindings/market_risk`. The planned target `src/calculation_bindings/market_risk/compatibility.rs` appears in the [pinned master](../../../WIRE-DESIGN.md) at source line 1143.

Exact planned placement: [pinned master](../../../WIRE-DESIGN.md) at source line 1143; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting.

# Invariants

Round-trip exact value, currency, scale and presence; null, missing, unknown and zero are distinct. Receipt references require owner verification, not a wire success status. For compatibility, preserve original scoped identity and revision at its durable checkpoint; an unknown outcome cannot justify a duplicate or reuse stale authority.

Reconciliation rule: Market-risk DTO compatibility metadata identifies source schema and supported mapping edition, leaving unsupported results explicit.

# Integration

```text
exact Common types and approved owner evidence
   ↓
compatibility
   ↓
financial representation and validated readers
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible compatibility work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PrecisionUnsupported`, `UnitMismatch`, `ReceiptUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `exact_decimal`, `currency`, `quantity_unit`, `presence_kind`, `posting_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read fictional result DTO edition 3 absent from supported mapping list 1/2; report unsupported with original edition, not a substituted value.

Apply [W02](../../../WIRE-ACCEPTANCE-173.md#w02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
