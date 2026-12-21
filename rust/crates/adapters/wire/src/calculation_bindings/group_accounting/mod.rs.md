<!-- Src Calculation Bindings Group Accounting interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `acquisition.rs`, `compatibility.rs`, `consolidation.rs`, `goodwill_impairment.rs`, `partner_buyout.rs`, `partnership_allocation.rs`, `partnership_goodwill.rs`, `pensions.rs`, `request_mapping.rs`, `response_mapping.rs`. The pinned owner design declares `src/calculation_bindings/group_accounting/mod.rs` at line 1099.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Round-trip exact value, currency, scale and presence; null, missing, unknown and zero are distinct. Receipt references require owner verification, not a wire success status. Expose only the mapped local interfaces: `acquisition.rs`, `compatibility.rs`, `consolidation.rs`, `goodwill_impairment.rs`, `partner_buyout.rs`, `partnership_allocation.rs`, `partnership_goodwill.rs`, `pensions.rs`, `request_mapping.rs`, `response_mapping.rs`. Importing starts neither processing nor financial effects. Verify the declared composition of these previously qualified child contracts: `acquisition.rs`, `compatibility.rs`, `consolidation.rs`, `goodwill_impairment.rs`, `partner_buyout.rs`, `partnership_allocation.rs`, `partnership_goodwill.rs`, `pensions.rs`, `request_mapping.rs`, `response_mapping.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
exact Common types and approved owner evidence
   ↓
Src Calculation Bindings Group Accounting interface composition
   ↓
financial representation and validated readers
~~~

# Scalability

No semantic limit is imposed on eligible calculation bindings / group accounting module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PrecisionUnsupported`, `UnitMismatch`, `ReceiptUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `exact_decimal`, `currency`, `quantity_unit`, `presence_kind`, `posting_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Round-trip 123456789012345678901.550001 and distinguish absent, explicit null and exact zero. A typed transport success without a ledger receipt cannot be shown as posted. For this module, compare closure over `acquisition.rs`, `compatibility.rs`, `consolidation.rs`, `goodwill_impairment.rs`, `partner_buyout.rs`, `partnership_allocation.rs`, `partnership_goodwill.rs`, `pensions.rs`, `request_mapping.rs`, `response_mapping.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
