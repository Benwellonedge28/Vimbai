<!-- Src Receiving Exceptions composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `damaged_receipt.rs`, `excess_receipt.rs`, `incorrect_item.rs`, `rejected_receipt.rs`, `short_receipt.rs`, `unidentified_receipt.rs`. The pinned owner design declares `src/receiving/exceptions/mod.rs` at line 739.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Planned, dispatched, received, accepted, quarantined, in-transit and posted remain separate. Movement quantities and paired legs reconcile at the owner’s cutoff. Production complete does not give stock availability until Inventory acceptance. Expose these mapped children: `damaged_receipt.rs`, `excess_receipt.rs`, `incorrect_item.rs`, `rejected_receipt.rs`, `short_receipt.rs`, `unidentified_receipt.rs`. Module load is inert and cannot alter stock, offer or approval. Preserve child authority for `damaged_receipt.rs`, `excess_receipt.rs`, `incorrect_item.rs`, `rejected_receipt.rs`, `short_receipt.rs`, `unidentified_receipt.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
qualified purchase, dispatch, manufacturing and acceptance evidence
   ↓
Src Receiving Exceptions composition contract
   ↓
Inventory movements and review
~~~

# Scalability

No semantic limit is imposed on eligible receiving / exceptions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MovementIncomplete`, `QuantityMismatch`, `AcceptanceUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MovementId`, `StockItemId`, `SourceLocation`, `DestinationLocation`, `OwnerRef`, `Quantity`, `Unit`, `AcceptedEvidence`, `OperationId`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Ten ordered, nine dispatched, eight arrived, seven accepted. Keep all quantities distinct and one received but not accepted; do not create 10 on-hand units or any ledger posting. Independently exercise the boundary with `damaged_receipt.rs`, `excess_receipt.rs`, `incorrect_item.rs`, `rejected_receipt.rs`, `short_receipt.rs`, `unidentified_receipt.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
