<!-- Src Procurement Audit module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named procurement audit module interfaces, including `conflict_of_interest_assessment.rs`, `contract_award_assessment.rs`, `goods_receipt_assessment.rs`, `invoice_matching_assessment.rs`, `payment_authorisation_assessment.rs`, `procurement_conclusion.rs`, `procurement_policy_reference.rs`, `procurement_scope.rs`, `purchase_order_assessment.rs`, `requisition_assessment.rs`, `supplier_selection_assessment.rs`, `tender_assessment.rs`. The pinned owner design declares `src/procurement_audit/mod.rs` at line 1988.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Expose only the mapped child interfaces from this root: `conflict_of_interest_assessment.rs`, `contract_award_assessment.rs`, `goods_receipt_assessment.rs`, `invoice_matching_assessment.rs`, `payment_authorisation_assessment.rs`, `procurement_conclusion.rs`, `procurement_policy_reference.rs`, `procurement_scope.rs`, `purchase_order_assessment.rs`, `requisition_assessment.rs`, `supplier_selection_assessment.rs`, `tender_assessment.rs`. Importing them does not create an engagement or grant authority. Expose each previously verified child interface only in its declared role: `conflict_of_interest_assessment.rs`, `contract_award_assessment.rs`, `goods_receipt_assessment.rs`, `invoice_matching_assessment.rs`, `payment_authorisation_assessment.rs`, `procurement_conclusion.rs`, `procurement_policy_reference.rs`, `procurement_scope.rs`, `purchase_order_assessment.rs`, `requisition_assessment.rs`, `supplier_selection_assessment.rs`, `tender_assessment.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified business-domain and finance evidence owners
   ↓
Src Procurement Audit module boundary
   ↓
sector-specific assertion results
~~~

# Scalability

No semantic limit is imposed on eligible procurement audit module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `OwnerEvidenceMissing`, `LifecycleUnverified`, `ScopeMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [D](../../AUDIT-ACCEPTANCE-150.md#d) with this independently seeded, synthetic Audit assertion:

Compose approved requisition, unverified tender completeness and unmatched award. Keep the whole incomplete with each child result independently identifiable; no owner writes.

Record the frozen scope, original owner evidence and observed disposition. Audit must not mutate the source records, make payments, or post adjustments.

Retain the separate pre-existing module or projection fixture: In a synthetic composition fixture, import each previously qualified child (`conflict_of_interest_assessment.rs`, `contract_award_assessment.rs`, `goods_receipt_assessment.rs`, `invoice_matching_assessment.rs`, `payment_authorisation_assessment.rs`, `procurement_conclusion.rs`, `procurement_policy_reference.rs`, `procurement_scope.rs`, `purchase_order_assessment.rs`, `requisition_assessment.rs`, `supplier_selection_assessment.rs`, `tender_assessment.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
