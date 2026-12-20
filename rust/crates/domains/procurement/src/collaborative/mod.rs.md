<!-- Src Collaborative interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation_agreement.rs`, `collaborative_purchase.rs`, `fulfilment_allocation.rs`, `group_purchase.rs`, `joint_sourcing.rs`, `participant_commitment_reference.rs`, `participant_reference.rs`, `pooled_requirement.rs`, `purchasing_authority.rs`, `reconciliation.rs`, `shared_framework.rs`, `withdrawal.rs`. The pinned owner design declares `src/collaborative/mod.rs` at line 1790.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Keep sealed submission contents private until expressly qualified opening, then keep criteria version and independent review evidence. Bid, ranking, approved award and accepted agreement are separate; signals cannot select a supplier or execute award automatically. Expose the mapped child interfaces: `allocation_agreement.rs`, `collaborative_purchase.rs`, `fulfilment_allocation.rs`, `group_purchase.rs`, `joint_sourcing.rs`, `participant_commitment_reference.rs`, `participant_reference.rs`, `pooled_requirement.rs`, `purchasing_authority.rs`, `reconciliation.rs`, `shared_framework.rs`, `withdrawal.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Verify the declared composition of these previously qualified child contracts: `allocation_agreement.rs`, `collaborative_purchase.rs`, `fulfilment_allocation.rs`, `group_purchase.rs`, `joint_sourcing.rs`, `participant_commitment_reference.rs`, `participant_reference.rs`, `pooled_requirement.rs`, `purchasing_authority.rs`, `reconciliation.rs`, `shared_framework.rs`, `withdrawal.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified supplier records and approved sourcing rules
   ↓
Src Collaborative interface composition
   ↓
independent evaluation and award review
~~~

# Scalability

No semantic limit is imposed on eligible collaborative module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SubmissionClosed`, `OpeningDenied`, `ReviewUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SupplierId`, `TenderId`, `CriteriaEdition`, `SubmissionRef`, `Window`, `ReviewRole`, `DecisionRevision`, `AwardStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two qualified submissions have equal score and no approved tie rule. Store both and return review required; an unauthorized or prematurely timed reader sees no bid values. For this module, compare closure over `allocation_agreement.rs`, `collaborative_purchase.rs`, `fulfilment_allocation.rs`, `group_purchase.rs`, `joint_sourcing.rs`, `participant_commitment_reference.rs`, `participant_reference.rs`, `pooled_requirement.rs`, `purchasing_authority.rs`, `reconciliation.rs`, `shared_framework.rs`, `withdrawal.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
