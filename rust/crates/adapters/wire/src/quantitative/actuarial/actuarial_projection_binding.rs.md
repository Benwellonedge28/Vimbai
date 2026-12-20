<!-- Adapters/Wire actuarial projection binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the actuarial projection binding contract for Wire `quantitative/actuarial`. The planned target `src/quantitative/actuarial/actuarial_projection_binding.rs` appears in the pinned master at source line 781.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting; no external dispatch, authority change, or financial effect.

# Invariants

Round-trip exact value, currency, scale and presence; null, missing, unknown and zero are distinct. Receipt references require owner verification, not a wire success status. For actuarial projection binding, use current scope and established security-owner interfaces. Do not disclose unauthorized source content or metadata; no new cryptographic primitives and no elevation from input.

# Integration

~~~text
exact Common types and approved owner evidence
   ↓
Adapters/Wire actuarial projection binding contract
   ↓
financial representation and validated readers
~~~

# Scalability

No semantic limit is imposed on eligible actuarial projection binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PrecisionUnsupported`, `UnitMismatch`, `ReceiptUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `exact_decimal`, `currency`, `quantity_unit`, `presence_kind`, `posting_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Round-trip 123456789012345678901.550001 and distinguish absent, explicit null and exact zero. A typed transport success without a ledger receipt cannot be shown as posted. Verify the actuarial projection binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
