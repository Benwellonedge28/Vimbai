<!-- Adapters/Wire confidence interval binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the confidence interval binding contract for Wire `quantitative/statistics`. The planned target `src/quantitative/statistics/confidence_interval_binding.rs` appears in the pinned master at source line 787.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting; no external dispatch, authority change, or financial effect.

# Invariants

Round-trip exact value, currency, scale and presence; null, missing, unknown and zero are distinct. Receipt references require owner verification, not a wire success status. For confidence interval binding, bind the quantitative / statistics record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

# Integration

~~~text
exact Common types and approved owner evidence
   ↓
Adapters/Wire confidence interval binding contract
   ↓
financial representation and validated readers
~~~

# Scalability

No semantic limit is imposed on eligible confidence interval binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PrecisionUnsupported`, `UnitMismatch`, `ReceiptUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `exact_decimal`, `currency`, `quantity_unit`, `presence_kind`, `posting_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Round-trip 123456789012345678901.550001 and distinguish absent, explicit null and exact zero. A typed transport success without a ledger receipt cannot be shown as posted. Verify the confidence interval binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
