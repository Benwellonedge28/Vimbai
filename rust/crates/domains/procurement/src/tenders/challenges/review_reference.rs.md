<!-- Procurement review reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the review reference contract for Procurement `tenders/challenges`. The planned target `src/tenders/challenges/review_reference.rs` appears in the pinned master at source line 1044.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions; no live external communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Keep sealed submission contents private until expressly qualified opening, then keep criteria version and independent review evidence. Bid, ranking, approved award and accepted agreement are separate; signals cannot select a supplier or execute award automatically. Keep review reference scoped to its issuer, original recorded purpose and revision. Scope or authority cannot be inferred from a label, vendor submission or document existence

# Integration

~~~text
qualified supplier records and approved sourcing rules
   ↓
Procurement review reference contract
   ↓
independent evaluation and award review
~~~

# Scalability

No semantic limit is imposed on eligible review reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `SubmissionClosed`, `OpeningDenied`, `ReviewUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `SupplierId`, `TenderId`, `CriteriaEdition`, `SubmissionRef`, `Window`, `ReviewRole`, `DecisionRevision`, `AwardStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Two qualified submissions have equal score and no approved tie rule. Store both and return review required; an unauthorized or prematurely timed reader sees no bid values. Check the archived review reference invariant at this exact owner boundary. Assert that missing or incompatible proof does not qualify a new dependent effect
