<!-- Component Issue evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the component issue contract for Inventory `composition/kitting`. The pinned owner design declares `src/composition/kitting/component_issue.rs` at line 1338.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

An issue reference binds to its exact allocation and source-bin lineage, not a different bin with same SKU.

# Integration

~~~text
qualified purchase, dispatch, manufacturing and acceptance evidence
   ↓
Component Issue evidence boundary
   ↓
Inventory movements and review
~~~

# Scalability

No semantic limit is imposed on eligible component issue work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MovementIncomplete`, `QuantityMismatch`, `AcceptanceUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MovementId`, `StockItemId`, `SourceLocation`, `DestinationLocation`, `OwnerRef`, `Quantity`, `Unit`, `AcceptedEvidence`, `OperationId`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Ten ordered, nine dispatched, eight arrived, seven accepted. Keep all quantities distinct and one received but not accepted; do not create 10 on-hand units or any ledger posting. Proposed boundary test: Reserve six in bin A and observe four from B; show scope mismatch and infer no complete kit.
