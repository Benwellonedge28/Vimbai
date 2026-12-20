<!-- Src Qualification composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `application.rs`, `assessment.rs`, `certification_reference.rs`, `compliance_reference.rs`, `decision.rs`, `delivery_capacity.rs`, `eligibility_criteria.rs`, `expiry.rs`, `financial_capacity_reference.rs`, `insurance_reference.rs`, `licence_reference.rs`, `qualification.rs`, `qualification_profile.rs`, `requalification.rs`, `supporting_evidence.rs`, `suspension.rs`, `technical_capacity.rs`. The pinned owner design declares `src/qualification/mod.rs` at line 870.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Keep sealed submission contents private until expressly qualified opening, then keep criteria version and independent review evidence. Bid, ranking, approved award and accepted agreement are separate; signals cannot select a supplier or execute award automatically. Expose the mapped child interfaces: `application.rs`, `assessment.rs`, `certification_reference.rs`, `compliance_reference.rs`, `decision.rs`, `delivery_capacity.rs`, `eligibility_criteria.rs`, `expiry.rs`, `financial_capacity_reference.rs`, `insurance_reference.rs`, `licence_reference.rs`, `qualification.rs`, `qualification_profile.rs`, `requalification.rs`, `supporting_evidence.rs`, `suspension.rs`, `technical_capacity.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Preserve child authority for `application.rs`, `assessment.rs`, `certification_reference.rs`, `compliance_reference.rs`, `decision.rs`, `delivery_capacity.rs`, `eligibility_criteria.rs`, `expiry.rs`, `financial_capacity_reference.rs`, `insurance_reference.rs`, `licence_reference.rs`, `qualification.rs`, `qualification_profile.rs`, `requalification.rs`, `supporting_evidence.rs`, `suspension.rs`, `technical_capacity.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
qualified supplier records and approved sourcing rules
   ↓
Src Qualification composition contract
   ↓
independent evaluation and award review
~~~

# Scalability

No semantic limit is imposed on eligible qualification module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SubmissionClosed`, `OpeningDenied`, `ReviewUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SupplierId`, `TenderId`, `CriteriaEdition`, `SubmissionRef`, `Window`, `ReviewRole`, `DecisionRevision`, `AwardStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Two qualified submissions have equal score and no approved tie rule. Store both and return review required; an unauthorized or prematurely timed reader sees no bid values. Independently exercise the boundary with `application.rs`, `assessment.rs`, `certification_reference.rs`, `compliance_reference.rs`, `decision.rs`, `delivery_capacity.rs`, `eligibility_criteria.rs`, `expiry.rs`, `financial_capacity_reference.rs`, `insurance_reference.rs`, `licence_reference.rs`, `qualification.rs`, `qualification_profile.rs`, `requalification.rs`, `supporting_evidence.rs`, `suspension.rs`, `technical_capacity.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
