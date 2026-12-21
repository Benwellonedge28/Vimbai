<!-- Matching comparisons; planned design only, no implementation claimed. -->

# Ownership

This file owns the matching comparisons module public surface, including charges.rs, contractual_terms.rs, currency.rs, delivery.rs, discounts.rs, quantity.rs, tax_reference.rs, unit_price.rs. The pinned owner design declares `src/matching/comparisons/mod.rs` at line 1508.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Separate ordered, dispatched, received, inspected, accepted and rejected quantities. Approved inspection or arrival is not acceptance; Inventory owns durable stock movements. Match exact same line, eligible acceptance, scope, currency and quantity. Returns reference original accepted records. Expose the mapped child interfaces: `charges.rs`, `contractual_terms.rs`, `currency.rs`, `delivery.rs`, `discounts.rs`, `quantity.rs`, `tax_reference.rs`, `unit_price.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

# Integration

~~~text
scoped order, actual receipts and verified inspection evidence
   ↓
Matching comparisons
   ↓
acceptance reconciliation and payable candidate
~~~

# Scalability

No semantic limit is imposed on eligible matching / comparisons module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QuantityExceeded`, `AcceptanceMissing`, `MatchAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OrderId`, `LineId`, `ShipmentRef`, `ReceivedRef`, `InspectionRef`, `AcceptedQuantity`, `Unit`, `Scope`, `InvoiceRef`, `MatchStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. 12 ordered, 10 dispatched/received, 9 accepted and 1 held. Three remain unaccepted against order; at USD 2.50 each a USD 25 supplier bill has USD 22.50 acceptance evidence and USD 2.50 discrepancy. No payable or payment from dispatch alone. For matching comparisons, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for charges.rs, contractual_terms.rs, currency.rs, delivery.rs, discounts.rs, quantity.rs, tax_reference.rs, unit_price.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.
