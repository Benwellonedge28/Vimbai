<!-- Carrier Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the carrier reference contract for Inventory `dispatch`. The pinned owner design declares `src/dispatch/carrier_reference.rs` at line 890.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Planned, dispatched, received, accepted, quarantined, in-transit and posted remain separate. Movement quantities and paired legs reconcile at the owner’s cutoff. Production complete does not give stock availability until Inventory acceptance. Link qualified carrier reference to stable source, version, scope and typed status; presence of a reference does not itself establish completed operation.

# Integration

~~~text
qualified purchase, dispatch, manufacturing and acceptance evidence
   ↓
Carrier Reference evidence boundary
   ↓
Inventory movements and review
~~~

# Scalability

No semantic limit is imposed on eligible carrier reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MovementIncomplete`, `QuantityMismatch`, `AcceptanceUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MovementId`, `StockItemId`, `SourceLocation`, `DestinationLocation`, `OwnerRef`, `Quantity`, `Unit`, `AcceptedEvidence`, `OperationId`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Ten ordered, nine dispatched, eight arrived, seven accepted. Keep all quantities distinct and one received but not accepted; do not create 10 on-hand units or any ledger posting. At the carrier reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Link qualified carrier reference to stable source, version, scope and typed status; presence of a reference does not itself establish completed operation. Compare the independent source result, not an inferred write.
