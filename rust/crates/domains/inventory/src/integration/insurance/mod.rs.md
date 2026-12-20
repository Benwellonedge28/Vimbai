<!-- Integration insurance interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped integration insurance public surface, including claim_reference.rs, coverage_reference.rs, insured_stock_reference.rs, stock_loss_evidence.rs. The pinned owner design declares `src/integration/insurance/mod.rs` at line 2105.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

References to Catalogue, Sales, Procurement, documents and other owners do not confer stock authority outside Inventory. A candidate, sensor record, source approval, business delivery or transport acknowledgement cannot imply stock acceptance or financial settlement. Expose these mapped children: `claim_reference.rs`, `coverage_reference.rs`, `insured_stock_reference.rs`, `stock_loss_evidence.rs`. Module load is inert and cannot alter stock, offer or approval.

# Integration

~~~text
qualified specialized owner evidence
   ↓
Integration insurance interface boundary
   ↓
scoped Inventory handoff and independent owner review
~~~

# Scalability

No semantic limit is imposed on eligible integration / insurance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OwnerReceiptMissing`, `ScopeMismatch`, `QuantityUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ItemRef`, `SourceOwner`, `SourceRecordId`, `SourceRevision`, `Quantity`, `Unit`, `ReceiptKind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A till reports synchronized sale and transported goods report delivered, but no Inventory acceptance receipt exists. Do not display moved stock, received inventory, or a ledger effect. For integration insurance, use the following isolated fixture assertion: Import the named documented public surface for claim_reference.rs, coverage_reference.rs, insured_stock_reference.rs, stock_loss_evidence.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
