<!-- Evaluation interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped evaluation public surface, including commercial_evaluation.rs, consensus_assessment.rs, criteria_version.rs, delivery_evaluation.rs, disqualification.rs, eligibility_check.rs, evaluation.rs, evaluation_criteria.rs, evaluation_plan.rs, evaluation_report.rs. The pinned owner design declares `src/evaluation/mod.rs` at line 1065.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Keep sealed submission contents private until expressly qualified opening, then keep criteria version and independent review evidence. Bid, ranking, approved award and accepted agreement are separate; signals cannot select a supplier or execute award automatically. Expose the mapped child interfaces: `commercial_evaluation.rs`, `consensus_assessment.rs`, `criteria_version.rs`, `delivery_evaluation.rs`, `disqualification.rs`, `eligibility_check.rs`, `evaluation.rs`, `evaluation_criteria.rs`, `evaluation_plan.rs`, `evaluation_report.rs`, `evaluator_reference.rs`, `financial_evaluation.rs`, `individual_assessment.rs`, `justification.rs`, `quality_evaluation.rs`, `ranking.rs`, `scoring.rs`, `sustainability_evaluation.rs`, `technical_evaluation.rs`, `tie_resolution.rs`, `weighting.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

# Integration

~~~text
qualified supplier records and approved sourcing rules
   ↓
Evaluation interface boundary
   ↓
independent evaluation and award review
~~~

# Scalability

No semantic limit is imposed on eligible evaluation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SubmissionClosed`, `OpeningDenied`, `ReviewUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SupplierId`, `TenderId`, `CriteriaEdition`, `SubmissionRef`, `Window`, `ReviewRole`, `DecisionRevision`, `AwardStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two qualified submissions have equal score and no approved tie rule. Store both and return review required; an unauthorized or prematurely timed reader sees no bid values. For evaluation, use the following isolated fixture assertion: Import the named documented public surface for commercial_evaluation.rs, consensus_assessment.rs, criteria_version.rs, delivery_evaluation.rs, disqualification.rs, eligibility_check.rs, evaluation.rs, evaluation_criteria.rs, evaluation_plan.rs, evaluation_report.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
