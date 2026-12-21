<!-- Adapters/Wire historical probability of default contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the historical probability of default contract for Wire `calculation_bindings/market_risk`. The planned target `src/calculation_bindings/market_risk/historical_probability_of_default.rs` appears in the pinned master at source line 1137.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting; no external dispatch, authority change, or financial effect.

# Invariants

Round-trip exact value, currency, scale and presence; null, missing, unknown and zero are distinct. Receipt references require owner verification, not a wire success status. For historical probability of default, bind the calculation bindings / market risk record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

# Integration

~~~text
exact Common types and approved owner evidence
   ↓
Adapters/Wire historical probability of default contract
   ↓
financial representation and validated readers
~~~

# Scalability

No semantic limit is imposed on eligible historical probability of default work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PrecisionUnsupported`, `UnitMismatch`, `ReceiptUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `exact_decimal`, `currency`, `quantity_unit`, `presence_kind`, `posting_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Round-trip 123456789012345678901.550001 and distinguish absent, explicit null and exact zero. A typed transport success without a ledger receipt cannot be shown as posted. Verify the historical probability of default result tracks its own scoped evidence; an unavailable owner result stays unresolved.
