<!-- Competition requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns the competition requirements contract for Procurement `public_procurement`. The pinned owner design declares `src/public_procurement/competition_requirements.rs` at line 1761.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Keep sealed submission contents private until expressly qualified opening, then keep criteria version and independent review evidence. Bid, ranking, approved award and accepted agreement are separate; signals cannot select a supplier or execute award automatically. Attach competition requirements to the exact named public procurement boundary, keeping claimed, accepted and independently verified status separate.

# Integration

~~~text
qualified supplier records and approved sourcing rules
   ↓
Competition requirements
   ↓
independent evaluation and award review
~~~

# Scalability

No semantic limit is imposed on eligible competition requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SubmissionClosed`, `OpeningDenied`, `ReviewUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SupplierId`, `TenderId`, `CriteriaEdition`, `SubmissionRef`, `Window`, `ReviewRole`, `DecisionRevision`, `AwardStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Original named scenario: Two qualified submissions have equal score and no approved tie rule. Store both and return review required; an unauthorized or prematurely timed reader sees no bid values. Module-only assertion: For two qualified, tied submissions, preserve distinct criteria and source keys and require the approved tie procedure; no award proof follows from a comparison.
