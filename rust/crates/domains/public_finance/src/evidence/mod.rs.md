<!-- Src Evidence module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named evidence module interfaces, including `accounting_receipt_reference.rs`, `appropriation_evidence.rs`, `borrowing_evidence.rs`, `budget_execution_evidence.rs`, `evidence_reference.rs`, `expenditure_evidence.rs`, `fiscal_authority_evidence.rs`, `fiscal_statistical_evidence.rs`, `guarantee_evidence.rs`, `ledger_commitment_reference.rs`, `legislative_evidence.rs`, `provenance.rs`, `publication_evidence.rs`, `revenue_evidence.rs`, `transfer_evidence.rs`, `verification.rs`. The pinned owner design declares `src/evidence/mod.rs` at line 3108.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Inspection references and controls do not prove independent assurance; signed approval, economic occurrence, current authorization and ledger commitment require separate evidence. No legal determination implied by conformance reporting. Expose these declared child interfaces: `accounting_receipt_reference.rs`, `appropriation_evidence.rs`, `borrowing_evidence.rs`, `budget_execution_evidence.rs`, `evidence_reference.rs`, `expenditure_evidence.rs`, `fiscal_authority_evidence.rs`, `fiscal_statistical_evidence.rs`, `guarantee_evidence.rs`, `ledger_commitment_reference.rs`, `legislative_evidence.rs`, `provenance.rs`, `publication_evidence.rs`, `revenue_evidence.rs`, `transfer_evidence.rs`, `verification.rs`. Importing them does not grant fiscal authority or perform an effect. Expose each previously verified child interface only in its declared role: `accounting_receipt_reference.rs`, `appropriation_evidence.rs`, `borrowing_evidence.rs`, `budget_execution_evidence.rs`, `evidence_reference.rs`, `expenditure_evidence.rs`, `fiscal_authority_evidence.rs`, `fiscal_statistical_evidence.rs`, `guarantee_evidence.rs`, `ledger_commitment_reference.rs`, `legislative_evidence.rs`, `provenance.rs`, `publication_evidence.rs`, `revenue_evidence.rs`, `transfer_evidence.rs`, `verification.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized oversight and source evidence
   ↓
Src Evidence module boundary
   ↓
independent audit and scrutiny review
~~~

# Scalability

No semantic limit is imposed on eligible evidence module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `CoverageUnproved`, `ReceiptMismatch`, `ReviewRequired`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `MandateRef`, `Scope`, `SourceRevision`, `ControlRef`, `ApprovalReceipt`, `PostingReceipt`, `CoverageStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. An appropriation approval is recorded but no durable spending receipt exists. Oversight records approved authority and unverified posting separately; a valid source attachment does not prove a complete trail. In a synthetic composition fixture, import each previously qualified child (`accounting_receipt_reference.rs`, `appropriation_evidence.rs`, `borrowing_evidence.rs`, `budget_execution_evidence.rs`, `evidence_reference.rs`, `expenditure_evidence.rs`, `fiscal_authority_evidence.rs`, `fiscal_statistical_evidence.rs`, `guarantee_evidence.rs`, `ledger_commitment_reference.rs`, `legislative_evidence.rs`, `provenance.rs`, `publication_evidence.rs`, `revenue_evidence.rs`, `transfer_evidence.rs`, `verification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
