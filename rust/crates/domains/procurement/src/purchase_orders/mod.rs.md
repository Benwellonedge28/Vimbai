<!-- Purchase orders; planned design only, no implementation claimed. -->

# Ownership

This file owns the purchase orders module public surface, including amendment.rs, approval_reference.rs, cancellation.rs, change_order.rs, closure.rs, creation.rs, issuance.rs, numbering.rs. The pinned owner design declares `src/purchase_orders/mod.rs` at line 1212.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Approved award is not acceptance or purchase order. Defer commercial record ownership to qualified Purchases/Contracts ports after award, and Budgeting owns reservations. Maintain exact allowed quantities, stable line refs and original approval. A cancellation cannot undo accepted goods by erasing history. Expose the mapped child interfaces: `allocations/`, `amendment.rs`, `approval_reference.rs`, `cancellation.rs`, `change_order.rs`, `closure.rs`, `creation.rs`, `issuance.rs`, `numbering.rs`, `purchase_order.rs`, `purchase_order_line.rs`, `purchase_order_revision.rs`, `reopening.rs`, `schedules/`, `status.rs`, `submission.rs`, `supplier_acknowledgement.rs`, `suspension.rs`, `validation.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

# Integration

~~~text
approved award, agreement terms and Budgeting evidence
   ↓
Purchase orders
   ↓
qualified order and fulfillment authorization
~~~

# Scalability

No semantic limit is imposed on eligible purchase orders module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AwardUnaccepted`, `ReservationMissing`, `LimitExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AwardRef`, `AgreementEdition`, `OrderId`, `LineId`, `Unit`, `Amount`, `Currency`, `QuantityAuthorized`, `ReservationReceipt`, `DecisionRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A framework ceiling permits 12 units and two authorized calloffs race for 8 each. At most one 8-unit calloff can reserve capacity at the original revision; an awarded amount alone creates no payable. For purchase orders, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for amendment.rs, approval_reference.rs, cancellation.rs, change_order.rs, closure.rs, creation.rs, issuance.rs, numbering.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.
