<!-- Wire ledger checkpoint binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the ledger checkpoint binding contract for Wire `ledger_binding`. The planned target `src/ledger_binding/ledger_checkpoint_binding.rs` appears in the pinned master at source line 2066.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Round-trip exact value, currency, scale and presence; null, missing, unknown and zero are distinct. Receipt references require owner verification, not a wire success status. For ledger checkpoint binding, preserve original scoped identity and revision at its durable checkpoint; an unknown outcome cannot justify a duplicate or reuse stale authority.

# Integration

~~~text
exact Common types and approved owner evidence
   ↓
Wire ledger checkpoint binding
   ↓
financial representation and validated readers
~~~

# Scalability

No semantic limit is imposed on eligible ledger checkpoint binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PrecisionUnsupported`, `UnitMismatch`, `ReceiptUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `exact_decimal`, `currency`, `quantity_unit`, `presence_kind`, `posting_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Round-trip 123456789012345678901.550001 and distinguish absent, explicit null and exact zero. A typed transport success without a ledger receipt cannot be shown as posted. Separately verify this ledger checkpoint binding read model reports unavailable rather than making an unqualified owner result appear complete.
