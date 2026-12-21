<!-- Procurement allocation agreement contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the allocation agreement contract for Procurement `collaborative`. The planned target `src/collaborative/allocation_agreement.rs` appears in the pinned master at source line 1798.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Keep sealed submission contents private until expressly qualified opening, then keep criteria version and independent review evidence. Bid, ranking, approved award and accepted agreement are separate; signals cannot select a supplier or execute award automatically. Carry allocation agreement with exact qualified currency/units, calculation basis and owner edition. Unknown or incompatible basis cannot be interpreted as an observed zero

# Integration

~~~text
qualified supplier records and approved sourcing rules
   ↓
Procurement allocation agreement contract
   ↓
independent evaluation and award review
~~~

# Scalability

No semantic limit is imposed on eligible allocation agreement work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `SubmissionClosed`, `OpeningDenied`, `ReviewUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `SupplierId`, `TenderId`, `CriteriaEdition`, `SubmissionRef`, `Window`, `ReviewRole`, `DecisionRevision`, `AwardStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Two qualified submissions have equal score and no approved tie rule. Store both and return review required; an unauthorized or prematurely timed reader sees no bid values. Exercise the archived allocation agreement invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
