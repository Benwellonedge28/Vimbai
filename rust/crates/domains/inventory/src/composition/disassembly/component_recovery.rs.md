<!-- Component Recovery evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the component recovery contract for Inventory `composition/disassembly`. The pinned owner design declares `src/composition/disassembly/component_recovery.rs` at line 1345.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Credit a recovered component only to its own accepted quantity, source assembly and destination; unmatched components remain discrepancies.

# Integration

~~~text
qualified purchase, dispatch, manufacturing and acceptance evidence
   ↓
Component Recovery evidence boundary
   ↓
Inventory movements and review
~~~

# Scalability

No semantic limit is imposed on eligible component recovery work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MovementIncomplete`, `QuantityMismatch`, `AcceptanceUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MovementId`, `StockItemId`, `SourceLocation`, `DestinationLocation`, `OwnerRef`, `Quantity`, `Unit`, `AcceptedEvidence`, `OperationId`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Ten ordered, nine dispatched, eight arrived, seven accepted. Keep all quantities distinct and one received but not accepted; do not create 10 on-hand units or any ledger posting. Proposed boundary test: List two recovered clamps and one accepted item and location. Report one traceable credit and one discrepancy.
