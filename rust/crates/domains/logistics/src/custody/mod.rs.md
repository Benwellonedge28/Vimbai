<!-- Custody; planned design only, no implementation claimed. -->

# Ownership

This file owns the custody module public surface, including custodian.rs, custody_reference.rs, custody_state.rs, discrepancy.rs, disputed_custody.rs, missing_custody.rs, reconciliation.rs. The pinned owner design declares `src/custody/mod.rs` at line 1473.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Differentiate packed, dispatched, physically arrived, custody accepted, inspected and independently accepted inventory. Count only qualified leg/handling-unit transitions. These are record contracts, not loading, routing or vehicle instructions. Expose the mapped child interfaces: `custodian.rs`, `custody_reference.rs`, `custody_state.rs`, `discrepancy.rs`, `disputed_custody.rs`, `evidence/`, `missing_custody.rs`, `reconciliation.rs`, `transfer/`. Importing does not submit a bid, order, approve, dispatch or accept goods.

# Integration

~~~text
scoped authorized handover and movement observations
   ↓
Custody
   ↓
qualification of custody and Logistics completion
~~~

# Scalability

No semantic limit is imposed on eligible custody module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CustodyGap`, `AcceptanceMissing`, `QuantityConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConsignmentId`, `LegId`, `UnitRef`, `ExactQuantity`, `Unit`, `FromCustodian`, `ToCustodian`, `ObservedAt`, `AcceptanceReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Ten cartons dispatched; warehouse confirms receipt of eight and accepts seven. Report 10 dispatched, 8 custody received, 7 accepted. Unconfirmed cartons and held one remain separate. For custody, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for custodian.rs, custody_reference.rs, custody_state.rs, discrepancy.rs, disputed_custody.rs, missing_custody.rs, reconciliation.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.
