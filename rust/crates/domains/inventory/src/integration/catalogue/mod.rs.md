<!-- Src Integration Catalogue module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named catalogue module interfaces, including `classification_reference.rs`, `packaging_reference.rs`, `product_reference.rs`, `product_revision_binding.rs`, `variant_reference.rs`. The pinned owner design declares `src/integration/catalogue/mod.rs` at line 2048.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

References to Catalogue, Sales, Procurement, documents and other owners do not confer stock authority outside Inventory. A candidate, sensor record, source approval, business delivery or transport acknowledgement cannot imply stock acceptance or financial settlement. Expose these mapped children: `classification_reference.rs`, `packaging_reference.rs`, `product_reference.rs`, `product_revision_binding.rs`, `variant_reference.rs`. Module load is inert and cannot alter stock, offer or approval. Expose each previously verified child interface only in its declared role: `classification_reference.rs`, `packaging_reference.rs`, `product_reference.rs`, `product_revision_binding.rs`, `variant_reference.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified specialized owner evidence
   ↓
Src Integration Catalogue module boundary
   ↓
scoped Inventory handoff and independent owner review
~~~

# Scalability

No semantic limit is imposed on eligible integration / catalogue module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OwnerReceiptMissing`, `ScopeMismatch`, `QuantityUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ItemRef`, `SourceOwner`, `SourceRecordId`, `SourceRevision`, `Quantity`, `Unit`, `ReceiptKind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A till reports synchronized sale and transported goods report delivered, but no Inventory acceptance receipt exists. Do not display moved stock, received inventory, or a ledger effect. In a synthetic composition fixture, import each previously qualified child (`classification_reference.rs`, `packaging_reference.rs`, `product_reference.rs`, `product_revision_binding.rs`, `variant_reference.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
