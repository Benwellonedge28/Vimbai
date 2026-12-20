<!-- Custody Handover Binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the custody handover binding contract for Inventory `dispatch`. The planned target `src/dispatch/custody_handover_binding.rs` is declared in its pinned owner design, line 893.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Keep sender, recipient and independently confirmed custody receipt on the exact dispatch line. Nine dispatched and eight arrived cannot by themselves establish all eight custody handovers. Planned, dispatched, received, accepted, quarantined, in-transit and posted remain separate. Movement quantities and paired legs reconcile at the owner’s cutoff. Production complete does not give stock availability until Inventory acceptance. For custody handover binding, bind current stock or source scope, exact quantity and owner evidence. Requested, observed, accepted and posted effects remain independent.

# Integration

~~~text
qualified purchase, dispatch, manufacturing and acceptance evidence
   ↓
Custody Handover Binding
   ↓
Inventory movements and review
~~~

# Scalability

No semantic limit is imposed on eligible custody handover binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MovementIncomplete`, `QuantityMismatch`, `AcceptanceUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MovementId`, `StockItemId`, `SourceLocation`, `DestinationLocation`, `OwnerRef`, `Quantity`, `Unit`, `AcceptedEvidence`, `OperationId`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Original suite case: Ten ordered, nine dispatched, eight arrived, seven accepted. Keep all quantities distinct and one received but not accepted; do not create 10 on-hand units or any ledger posting. Isolate this module with one fixture that satisfies its rule and one changing only the governed fact. Require this module-specific result: Keep sender, recipient and independently confirmed custody receipt on the exact dispatch line. Nine dispatched and eight arrived cannot by themselves establish all eight custody handovers.
