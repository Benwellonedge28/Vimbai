<!-- Procurement receiving location contract; planned design only, no implementation claimed. -->

# Ownership

This file owns Owns the scoped receiving location administrative evidence boundary in receiving; reconcile its original source and edition.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions; no live communications, procurement execution or stock/financial effects.

# Invariants

Separate ordered, dispatched, received, inspected, accepted and rejected quantities. Approved inspection or arrival is not acceptance; Inventory owns durable stock movements. Match exact same line, eligible acceptance, scope, currency and quantity. Returns reference original accepted records. For receiving location use original scoped line/consignment and exact quantity. Arrival, custody, accepted stock and posted costs require separate owner evidence

# Integration

~~~text
scoped order, actual receipts and verified inspection evidence
   ↓
Procurement receiving location contract
   ↓
acceptance reconciliation and payable candidate
~~~

# Scalability

No semantic limit is imposed on eligible receiving location work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results. Use the scoped receiving location key as the resume lower bound and mark incomplete output

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `QuantityExceeded`, `AcceptanceMissing`, `MatchAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `OrderId`, `LineId`, `ShipmentRef`, `ReceivedRef`, `InspectionRef`, `AcceptedQuantity`, `Unit`, `Scope`, `InvoiceRef`, `MatchStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** At the receiving location boundary, exercise Rev176 D with both its qualified proof and one wrong-scope or missing proof of the same type. Capture original result and explicit no-effect evidence; NotRun
