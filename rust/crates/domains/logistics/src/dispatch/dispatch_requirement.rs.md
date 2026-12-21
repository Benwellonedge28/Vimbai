<!-- Dispatch Requirement; planned design only, no implementation claimed. -->

# Ownership

This file owns the dispatch requirement contract for Logistics `dispatch`. The planned target `src/dispatch/dispatch_requirement.rs` is declared in its pinned owner design, line 1452.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Keep order line, needed count and effective date as declared requirements. A requirement for ten does not certify that any of the nine dispatched or seven independently accepted met it. Differentiate packed, dispatched, physically arrived, custody accepted, inspected and independently accepted inventory. Count only qualified leg/handling-unit transitions. These are record contracts, not loading, routing or vehicle instructions. For dispatch requirement use original scoped line/consignment and exact quantity. Arrival, custody, accepted stock and posted costs require separate owner evidence.

# Integration

~~~text
scoped authorized handover and movement observations
   ↓
Dispatch Requirement
   ↓
qualification of custody and Logistics completion
~~~

# Scalability

No semantic limit is imposed on eligible dispatch requirement work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CustodyGap`, `AcceptanceMissing`, `QuantityConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConsignmentId`, `LegId`, `UnitRef`, `ExactQuantity`, `Unit`, `FromCustodian`, `ToCustodian`, `ObservedAt`, `AcceptanceReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Original suite case: Ten cartons dispatched; warehouse confirms receipt of eight and accepts seven. Report 10 dispatched, 8 custody received, 7 accepted. Unconfirmed cartons and held one remain separate. Isolate this module with one fixture that satisfies its rule and one changing only the governed fact. Require this module-specific result: Keep order line, needed count and effective date as declared requirements. A requirement for ten does not certify that any of the nine dispatched or seven independently accepted met it.
