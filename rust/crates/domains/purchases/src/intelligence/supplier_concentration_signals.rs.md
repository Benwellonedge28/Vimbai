<!-- Purchases supplier concentration signals contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the supplier concentration signals contract for Purchases `intelligence`. The planned target `src/intelligence/supplier_concentration_signals.rs` appears in the pinned master at source line 2375.

# Does not own

This file does not own Inventory acceptance, bank movement, Accounts Payable recognition, ledger posting or authoritative supplier identity; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Ordered, dispatched, received, accepted, matched and paid remain distinct. Reports refer to exact acceptance and amounts; no payment or accounting from projections. For supplier concentration signals, retain exact amount and unit, original transaction ID and owner evidence. Match only independently supported quantities/amounts and do not infer commitment from transport

# Integration

~~~text
approved supplier terms and verified purchase facts
   ↓
Purchases supplier concentration signals contract
   ↓
procurement/payables review and scoped purchase reports
~~~

# Scalability

No semantic limit is imposed on eligible supplier concentration signals work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `AcceptanceMissing`, `InvoiceDisputed`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `purchase_id`, `supplier_ref`, `acceptance_ref`, `item_id`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Seven of ten units accepted at USD2 each; only USD14 of USD20 supports matching, leaving USD6 disputed and no automatic payment. Exercise the archived supplier concentration signals invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
