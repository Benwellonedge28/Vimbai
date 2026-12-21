# Ownership

This file owns the calculation bindings / market risk module surface contract for Wire `calculation_bindings/market_risk`. The planned target `src/calculation_bindings/market_risk/mod.rs` appears in the [pinned master](../../../WIRE-DESIGN.md) at source line 1133.

Exact planned placement: [pinned master](../../../WIRE-DESIGN.md) at source line 1133; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting.

# Invariants

Round-trip exact value, currency, scale and presence; null, missing, unknown and zero are distinct. Receipt references require owner verification, not a wire success status. Expose only the mapped local interfaces: `compatibility.rs`, `credit_risk.rs`, `financial_distress.rs`, `fraud_risk.rs`, `historical_probability_of_default.rs`, `options_pricing.rs`, `regulatory_ratios.rs`, `request_mapping.rs`, `response_mapping.rs`, `value_at_risk.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: The market-risk wire facade composes named data conversion contracts while preserving metric identity and exact supplied representation independently of decision outcomes. Direct child contracts: `compatibility.rs`, `credit_risk.rs`, `financial_distress.rs`, `fraud_risk.rs`, `historical_probability_of_default.rs`, `options_pricing.rs`, `regulatory_ratios.rs`, `request_mapping.rs`, `response_mapping.rs`, `value_at_risk.rs`.

# Integration

```text
exact Common types and approved owner evidence
   ↓
calculation bindings / market risk module surface
   ↓
financial representation and validated readers
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible calculation bindings / market risk module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PrecisionUnsupported`, `UnitMismatch`, `ReceiptUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `exact_decimal`, `currency`, `quantity_unit`, `presence_kind`, `posting_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Represent fictional risk result M1 at schema 1 and unsupported schema 3; show exact supported result and explicit unsupported outcome.

Apply [W02](../../../WIRE-ACCEPTANCE-173.md#w02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
