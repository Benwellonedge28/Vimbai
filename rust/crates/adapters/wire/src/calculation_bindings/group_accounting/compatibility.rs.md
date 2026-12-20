<!-- Calculation bindings / compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns the compatibility contract for Wire `calculation_bindings/group_accounting`. The planned target `src/calculation_bindings/group_accounting/compatibility.rs` appears in the [pinned master](../../../WIRE-DESIGN.md) at source line 1109.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting. No protected effect is executed here.

# Invariants

Round-trip exact value, currency, scale and presence; null, missing, unknown and zero are distinct. Receipt references require owner verification, not a wire success status. For compatibility, preserve original scoped identity and revision at its durable checkpoint; an unknown outcome cannot justify a duplicate or reuse stale authority. A versioned encoding or recorded status is not transport, authorization, delivery, or proof of an owner side effect.

# Integration

~~~text
exact Common types and approved owner evidence
   ↓
Calculation bindings / compatibility
   ↓
financial representation and validated readers
~~~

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

**Proposed; NotRun.** At src/calculation_bindings/group_accounting/compatibility.rs, use an isolated fixture for this contract: For compatibility, preserve original scoped identity and revision at its durable checkpoint; an unknown outcome cannot justify a duplicate or reuse stale authority. Remove one independently qualifying reference; report unavailable, incomplete, or unknown rather than promoting readiness.
