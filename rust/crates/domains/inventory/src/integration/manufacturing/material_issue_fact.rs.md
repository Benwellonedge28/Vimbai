<!-- Inventory material issue fact contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the material issue fact contract for Inventory `integration/manufacturing`. The planned target `src/integration/manufacturing/material_issue_fact.rs` appears in the pinned master at source line 2074.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

References to Catalogue, Sales, Procurement, documents and other owners do not confer stock authority outside Inventory. A candidate, sensor record, source approval, business delivery or transport acknowledgement cannot imply stock acceptance or financial settlement. Carry material issue fact as an explicit typed record of the integration / manufacturing boundary, retaining its evidence status and original subject.

# Integration

~~~text
qualified specialized owner evidence
   ↓
Inventory material issue fact contract
   ↓
scoped Inventory handoff and independent owner review
~~~

# Scalability

No semantic limit is imposed on eligible material issue fact work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OwnerReceiptMissing`, `ScopeMismatch`, `QuantityUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ItemRef`, `SourceOwner`, `SourceRecordId`, `SourceRevision`, `Quantity`, `Unit`, `ReceiptKind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A till reports synchronized sale and transported goods report delivered, but no Inventory acceptance receipt exists. Do not display moved stock, received inventory, or a ledger effect. Verify the material issue fact result tracks its own scoped evidence; an unavailable owner result stays unresolved.
