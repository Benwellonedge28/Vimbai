<!-- Src Evidence module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named evidence module interfaces, including `acceptance_evidence.rs`, `agreement_evidence.rs`, `approval_reference.rs`, `award_evidence.rs`, `chronology.rs`, `document_reference.rs`, `evaluation_evidence.rs`, `evidence_reference.rs`, `financial_reference.rs`, `matching_evidence.rs`, `order_evidence.rs`, `receipt_evidence.rs`, `requirement_evidence.rs`, `sourcing_evidence.rs`, `supplier_evidence.rs`, `tender_evidence.rs`, `verification.rs`. The pinned owner design declares `src/evidence/mod.rs` at line 1984.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Use separate scoped request, review and approval evidence against exact revision. Retain sealed or private record details, including existence metadata, under current authorization. Evidence checks do not imply legal compliance or operating effectiveness. Expose the mapped child interfaces: `acceptance_evidence.rs`, `agreement_evidence.rs`, `approval_reference.rs`, `award_evidence.rs`, `chronology.rs`, `document_reference.rs`, `evaluation_evidence.rs`, `evidence_reference.rs`, `financial_reference.rs`, `matching_evidence.rs`, `order_evidence.rs`, `receipt_evidence.rs`, `requirement_evidence.rs`, `sourcing_evidence.rs`, `supplier_evidence.rs`, `tender_evidence.rs`, `verification.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Expose each previously verified child interface only in its declared role: `acceptance_evidence.rs`, `agreement_evidence.rs`, `approval_reference.rs`, `award_evidence.rs`, `chronology.rs`, `document_reference.rs`, `evaluation_evidence.rs`, `evidence_reference.rs`, `financial_reference.rs`, `matching_evidence.rs`, `order_evidence.rs`, `receipt_evidence.rs`, `requirement_evidence.rs`, `sourcing_evidence.rs`, `supplier_evidence.rs`, `tender_evidence.rs`, `verification.rs`. Importing the group dispatches no work.

# Integration

~~~text
governed procurement policy and current scoped actor
   ↓
Src Evidence module boundary
   ↓
review and minimum-necessary disclosure
~~~

# Scalability

No semantic limit is imposed on eligible evidence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DecisionStale`, `DisclosureDenied`, `EvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ActorRef`, `RoleRef`, `Scope`, `Purpose`, `PolicyRevision`, `RequestRevision`, `ApprovalRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An approval for order revision R1 does not authorize different prices or quantity R2. Viewer access revoked after export prep prevents disclosure even if bytes exist. In a synthetic composition fixture, import each previously qualified child (`acceptance_evidence.rs`, `agreement_evidence.rs`, `approval_reference.rs`, `award_evidence.rs`, `chronology.rs`, `document_reference.rs`, `evaluation_evidence.rs`, `evidence_reference.rs`, `financial_reference.rs`, `matching_evidence.rs`, `order_evidence.rs`, `receipt_evidence.rs`, `requirement_evidence.rs`, `sourcing_evidence.rs`, `supplier_evidence.rs`, `tender_evidence.rs`, `verification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
