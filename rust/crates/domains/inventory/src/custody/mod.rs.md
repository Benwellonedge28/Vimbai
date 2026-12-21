<!-- Custody interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped custody public surface, including custodian_reference.rs, custody_discrepancy.rs, custody_verification.rs, inventory_custody_reference.rs, location_custody.rs. The pinned owner design declares `src/custody/mod.rs` at line 1128.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Planned, dispatched, received, accepted, quarantined, in-transit and posted remain separate. Movement quantities and paired legs reconcile at the owner’s cutoff. Production complete does not give stock availability until Inventory acceptance. Expose these mapped children: `custodian_reference.rs`, `custody_acceptance.rs`, `custody_discrepancy.rs`, `custody_release.rs`, `custody_verification.rs`, `inventory_custody_reference.rs`, `location_custody.rs`, `transport_handover_binding.rs`. Module load is inert and cannot alter stock, offer or approval.

# Integration

~~~text
qualified purchase, dispatch, manufacturing and acceptance evidence
   ↓
Custody interface boundary
   ↓
Inventory movements and review
~~~

# Scalability

No semantic limit is imposed on eligible custody module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MovementIncomplete`, `QuantityMismatch`, `AcceptanceUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MovementId`, `StockItemId`, `SourceLocation`, `DestinationLocation`, `OwnerRef`, `Quantity`, `Unit`, `AcceptedEvidence`, `OperationId`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Ten ordered, nine dispatched, eight arrived, seven accepted. Keep all quantities distinct and one received but not accepted; do not create 10 on-hand units or any ledger posting. For custody, use the following isolated fixture assertion: Import the named documented public surface for custodian_reference.rs, custody_discrepancy.rs, custody_verification.rs, inventory_custody_reference.rs, location_custody.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
