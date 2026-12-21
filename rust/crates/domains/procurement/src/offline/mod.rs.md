<!-- Offline; planned design only, no implementation claimed. -->

# Ownership

This file owns the offline module public surface, including authority_snapshot.rs, deferred_approval.rs, deferred_commitment.rs, deferred_submission.rs, freshness_requirements.rs, local_purchase_draft.rs, local_receipt_evidence.rs, local_requirement.rs. The pinned owner design declares `src/offline/mod.rs` at line 2329.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Atomic owned commitment and original outcome where supported; lost replies resolve by original operation. Offline candidate has no award/stock effect before authorization. Preserve qualified line/source links on migration; same count/amount is not enough. Expose the mapped child interfaces: `authority_snapshot.rs`, `deferred_approval.rs`, `deferred_commitment.rs`, `deferred_submission.rs`, `freshness_requirements.rs`, `local_purchase_draft.rs`, `local_receipt_evidence.rs`, `local_requirement.rs`, `local_requisition.rs`, `local_supplier_reference.rs`, `offline_capabilities.rs`, `offline_profile.rs`, `reconnect_reconciliation.rs`, `reference_data_snapshot.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

# Integration

~~~text
original scoped operation and qualified owner records
   ↓
Offline
   ↓
durable replay and migration qualification
~~~

# Scalability

No semantic limit is imposed on eligible offline module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `MigrationBlocked`, `AuthorityRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `SourceRef`, `Fence`, `OwnerReceipt`, `Outcome`, `MappingEdition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An approval result commits then reply is lost. Recover the same receipt once; competing or amended payload does not create another award. Swapped suppliers on equal totals block cutover. For offline, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for authority_snapshot.rs, deferred_approval.rs, deferred_commitment.rs, deferred_submission.rs, freshness_requirements.rs, local_purchase_draft.rs, local_receipt_evidence.rs, local_requirement.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.
