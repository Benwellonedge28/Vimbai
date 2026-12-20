<!-- Src Consumption Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `consumption_difference.rs`, `consumption_verification.rs`, `issued_vs_consumed.rs`, `unused_material_return.rs`. The pinned owner design declares `src/consumption/reconciliation/mod.rs` at line 1275.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Planned, dispatched, received, accepted, quarantined, in-transit and posted remain separate. Movement quantities and paired legs reconcile at the owner’s cutoff. Production complete does not give stock availability until Inventory acceptance. Expose these mapped children: `consumption_difference.rs`, `consumption_verification.rs`, `issued_vs_consumed.rs`, `unused_material_return.rs`. Module load is inert and cannot alter stock, offer or approval. Expose each previously verified child interface only in its declared role: `consumption_difference.rs`, `consumption_verification.rs`, `issued_vs_consumed.rs`, `unused_material_return.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified purchase, dispatch, manufacturing and acceptance evidence
   ↓
Src Consumption Reconciliation module boundary
   ↓
Inventory movements and review
~~~

# Scalability

No semantic limit is imposed on eligible consumption / reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MovementIncomplete`, `QuantityMismatch`, `AcceptanceUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MovementId`, `StockItemId`, `SourceLocation`, `DestinationLocation`, `OwnerRef`, `Quantity`, `Unit`, `AcceptedEvidence`, `OperationId`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Ten ordered, nine dispatched, eight arrived, seven accepted. Keep all quantities distinct and one received but not accepted; do not create 10 on-hand units or any ledger posting. In a synthetic composition fixture, import each previously qualified child (`consumption_difference.rs`, `consumption_verification.rs`, `issued_vs_consumed.rs`, `unused_material_return.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
