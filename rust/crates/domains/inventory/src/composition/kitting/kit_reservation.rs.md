<!-- Kit Reservation evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the kit reservation contract for Inventory `composition/kitting`. The pinned owner design declares `src/composition/kitting/kit_reservation.rs` at line 1337.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Keep each reservation against its pinned kit revision; stock substitutes in another version do not complete missing input.

# Integration

~~~text
qualified purchase, dispatch, manufacturing and acceptance evidence
   ↓
Kit Reservation evidence boundary
   ↓
Inventory movements and review
~~~

# Scalability

No semantic limit is imposed on eligible kit reservation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MovementIncomplete`, `QuantityMismatch`, `AcceptanceUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MovementId`, `StockItemId`, `SourceLocation`, `DestinationLocation`, `OwnerRef`, `Quantity`, `Unit`, `AcceptedEvidence`, `OperationId`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Ten ordered, nine dispatched, eight arrived, seven accepted. Keep all quantities distinct and one received but not accepted; do not create 10 on-hand units or any ledger posting. Proposed boundary test: Reserve one of two required parts, add substitute in a later revision, and keep the original incomplete.
