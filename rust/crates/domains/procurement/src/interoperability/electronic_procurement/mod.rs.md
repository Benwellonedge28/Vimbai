<!-- Interoperability electronic procurement; planned design only, no implementation claimed. -->

# Ownership

This file owns the interoperability electronic procurement module public surface, including catalogue_exchange_contract.rs, dispatch_advice_contract.rs, order_contract.rs, order_response_contract.rs, receipt_advice_contract.rs. The pinned owner design declares `src/interoperability/electronic_procurement/mod.rs` at line 2596.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Atomic owned commitment and original outcome where supported; lost replies resolve by original operation. Offline candidate has no award/stock effect before authorization. Preserve qualified line/source links on migration; same count/amount is not enough. Expose the mapped child interfaces: `catalogue_exchange_contract.rs`, `dispatch_advice_contract.rs`, `order_contract.rs`, `order_response_contract.rs`, `receipt_advice_contract.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

# Integration

~~~text
original scoped operation and qualified owner records
   ↓
Interoperability electronic procurement
   ↓
durable replay and migration qualification
~~~

# Scalability

No semantic limit is imposed on eligible interoperability / electronic procurement module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `MigrationBlocked`, `AuthorityRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `SourceRef`, `Fence`, `OwnerReceipt`, `Outcome`, `MappingEdition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An approval result commits then reply is lost. Recover the same receipt once; competing or amended payload does not create another award. Swapped suppliers on equal totals block cutover. For interoperability electronic procurement, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for catalogue_exchange_contract.rs, dispatch_advice_contract.rs, order_contract.rs, order_response_contract.rs, receipt_advice_contract.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.
