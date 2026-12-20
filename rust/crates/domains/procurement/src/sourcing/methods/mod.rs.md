<!-- Sourcing methods; planned design only, no implementation claimed. -->

# Ownership

This file owns the sourcing methods module public surface, including competitive_sourcing.rs, direct_sourcing.rs, emergency_sourcing.rs, extensible_method.rs, framework_sourcing.rs, restricted_sourcing.rs. The pinned owner design declares `src/sourcing/methods/mod.rs` at line 924.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Keep sealed submission contents private until expressly qualified opening, then keep criteria version and independent review evidence. Bid, ranking, approved award and accepted agreement are separate; signals cannot select a supplier or execute award automatically. Expose the mapped child interfaces: `competitive_sourcing.rs`, `direct_sourcing.rs`, `emergency_sourcing.rs`, `extensible_method.rs`, `framework_sourcing.rs`, `restricted_sourcing.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

# Integration

~~~text
qualified supplier records and approved sourcing rules
   ↓
Sourcing methods
   ↓
independent evaluation and award review
~~~

# Scalability

No semantic limit is imposed on eligible sourcing / methods module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SubmissionClosed`, `OpeningDenied`, `ReviewUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SupplierId`, `TenderId`, `CriteriaEdition`, `SubmissionRef`, `Window`, `ReviewRole`, `DecisionRevision`, `AwardStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two qualified submissions have equal score and no approved tie rule. Store both and return review required; an unauthorized or prematurely timed reader sees no bid values. For sourcing methods, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for competitive_sourcing.rs, direct_sourcing.rs, emergency_sourcing.rs, extensible_method.rs, framework_sourcing.rs, restricted_sourcing.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.
