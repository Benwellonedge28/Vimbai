<!-- Regulated Item Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the regulated item reference contract for Inventory `integration/compliance`. The pinned owner design declares `src/integration/compliance/regulated_item_reference.rs` at line 2120.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

References to Catalogue, Sales, Procurement, documents and other owners do not confer stock authority outside Inventory. A candidate, sensor record, source approval, business delivery or transport acknowledgement cannot imply stock acceptance or financial settlement. Link qualified regulated item reference to stable source, version, scope and typed status; presence of a reference does not itself establish completed operation.

# Integration

~~~text
qualified specialized owner evidence
   ↓
Regulated Item Reference evidence boundary
   ↓
scoped Inventory handoff and independent owner review
~~~

# Scalability

No semantic limit is imposed on eligible regulated item reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OwnerReceiptMissing`, `ScopeMismatch`, `QuantityUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ItemRef`, `SourceOwner`, `SourceRecordId`, `SourceRevision`, `Quantity`, `Unit`, `ReceiptKind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** A till reports synchronized sale and transported goods report delivered, but no Inventory acceptance receipt exists. Do not display moved stock, received inventory, or a ledger effect. At the regulated item reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Link qualified regulated item reference to stable source, version, scope and typed status; presence of a reference does not itself establish completed operation. Compare the independent source result, not an inferred write.
