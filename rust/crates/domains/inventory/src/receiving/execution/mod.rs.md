<!-- Src Receiving Execution interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `arrival_confirmation.rs`, `batch_capture.rs`, `condition_capture.rs`, `identity_verification.rs`, `quantity_verification.rs`, `receipt_confirmation.rs`, `serial_capture.rs`, `unloading_confirmation.rs`. The pinned owner design declares `src/receiving/execution/mod.rs` at line 728.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Planned, dispatched, received, accepted, quarantined, in-transit and posted remain separate. Movement quantities and paired legs reconcile at the owner’s cutoff. Production complete does not give stock availability until Inventory acceptance. Expose these mapped children: `arrival_confirmation.rs`, `batch_capture.rs`, `condition_capture.rs`, `identity_verification.rs`, `quantity_verification.rs`, `receipt_confirmation.rs`, `serial_capture.rs`, `unloading_confirmation.rs`. Module load is inert and cannot alter stock, offer or approval. Verify the declared composition of these previously qualified child contracts: `arrival_confirmation.rs`, `batch_capture.rs`, `condition_capture.rs`, `identity_verification.rs`, `quantity_verification.rs`, `receipt_confirmation.rs`, `serial_capture.rs`, `unloading_confirmation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified purchase, dispatch, manufacturing and acceptance evidence
   ↓
Src Receiving Execution interface composition
   ↓
Inventory movements and review
~~~

# Scalability

No semantic limit is imposed on eligible receiving / execution module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MovementIncomplete`, `QuantityMismatch`, `AcceptanceUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MovementId`, `StockItemId`, `SourceLocation`, `DestinationLocation`, `OwnerRef`, `Quantity`, `Unit`, `AcceptedEvidence`, `OperationId`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Ten ordered, nine dispatched, eight arrived, seven accepted. Keep all quantities distinct and one received but not accepted; do not create 10 on-hand units or any ledger posting. For this module, compare closure over `arrival_confirmation.rs`, `batch_capture.rs`, `condition_capture.rs`, `identity_verification.rs`, `quantity_verification.rs`, `receipt_confirmation.rs`, `serial_capture.rs`, `unloading_confirmation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
