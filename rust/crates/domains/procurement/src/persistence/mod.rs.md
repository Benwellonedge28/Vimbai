<!-- Src Persistence interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `acceptance_repository.rs`, `agreement_repository.rs`, `award_repository.rs`, `contracts.rs`, `dispute_repository.rs`, `evaluation_repository.rs`, `evidence_repository.rs`, `fulfilment_repository.rs`, `matching_repository.rs`, `operation_repository.rs`, `purchase_order_repository.rs`, `quotation_repository.rs`, `requirement_repository.rs`, `requisition_repository.rs`, `sourcing_repository.rs`, `supplier_relationship_repository.rs`, `tender_repository.rs`, `transaction_contract.rs`. The pinned owner design declares `src/persistence/mod.rs` at line 2214.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Atomic owned commitment and original outcome where supported; lost replies resolve by original operation. Offline candidate has no award/stock effect before authorization. Preserve qualified line/source links on migration; same count/amount is not enough. Expose the mapped child interfaces: `acceptance_repository.rs`, `agreement_repository.rs`, `award_repository.rs`, `contracts.rs`, `dispute_repository.rs`, `evaluation_repository.rs`, `evidence_repository.rs`, `fulfilment_repository.rs`, `matching_repository.rs`, `operation_repository.rs`, `purchase_order_repository.rs`, `quotation_repository.rs`, `requirement_repository.rs`, `requisition_repository.rs`, `sourcing_repository.rs`, `supplier_relationship_repository.rs`, `tender_repository.rs`, `transaction_contract.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Verify the declared composition of these previously qualified child contracts: `acceptance_repository.rs`, `agreement_repository.rs`, `award_repository.rs`, `contracts.rs`, `dispute_repository.rs`, `evaluation_repository.rs`, `evidence_repository.rs`, `fulfilment_repository.rs`, `matching_repository.rs`, `operation_repository.rs`, `purchase_order_repository.rs`, `quotation_repository.rs`, `requirement_repository.rs`, `requisition_repository.rs`, `sourcing_repository.rs`, `supplier_relationship_repository.rs`, `tender_repository.rs`, `transaction_contract.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original scoped operation and qualified owner records
   ↓
Src Persistence interface composition
   ↓
durable replay and migration qualification
~~~

# Scalability

No semantic limit is imposed on eligible persistence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `MigrationBlocked`, `AuthorityRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `SourceRef`, `Fence`, `OwnerReceipt`, `Outcome`, `MappingEdition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An approval result commits then reply is lost. Recover the same receipt once; competing or amended payload does not create another award. Swapped suppliers on equal totals block cutover. For this module, compare closure over `acceptance_repository.rs`, `agreement_repository.rs`, `award_repository.rs`, `contracts.rs`, `dispute_repository.rs`, `evaluation_repository.rs`, `evidence_repository.rs`, `fulfilment_repository.rs`, `matching_repository.rs`, `operation_repository.rs`, `purchase_order_repository.rs`, `quotation_repository.rs`, `requirement_repository.rs`, `requisition_repository.rs`, `sourcing_repository.rs`, `supplier_relationship_repository.rs`, `tender_repository.rs`, `transaction_contract.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
