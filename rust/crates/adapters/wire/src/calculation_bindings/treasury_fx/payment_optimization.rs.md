# Ownership

This file owns the payment optimization contract for Wire `calculation_bindings/treasury_fx`. The planned target `src/calculation_bindings/treasury_fx/payment_optimization.rs` appears in the [pinned master](../../../WIRE-DESIGN.md) at source line 1168.

Exact repository placement verified against [pinned master](../../../WIRE-DESIGN.md) line 1168 for `rust/crates/adapters/wire/src/calculation_bindings/treasury_fx/payment_optimization.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting.

# Invariants

Round-trip exact value, currency, scale and presence; null, missing, unknown and zero are distinct. Receipt references require owner verification, not a wire success status. For payment optimization, bind the calculation bindings / treasury fx record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

Reconciliation rule: Represent a supplied hypothetical optimization result as opaque exact numeric data with currency, presence and result edition; serialization cannot claim optimization, settlement or posting.

# Integration

```text
exact Common types and approved owner evidence
   ↓
payment optimization
   ↓
financial representation and validated readers
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible payment optimization work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PrecisionUnsupported`, `UnitMismatch`, `ReceiptUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `exact_decimal`, `currency`, `quantity_unit`, `presence_kind`, `posting_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Round-trip inert supplied result A of decimal 123456789012345678901.550001 in a labelled unit beside explicit zero result B and omitted result C; preserve exact representation and three presence kinds without calculating or executing a payment.

Case trace: [w02](../../../WIRE-ACCEPTANCE-173.md#w02).

Apply [W02](../../../WIRE-ACCEPTANCE-173.md#w02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
