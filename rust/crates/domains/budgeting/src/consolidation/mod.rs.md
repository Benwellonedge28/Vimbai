<!-- Src Consolidation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `budget_aggregation.rs`, `budget_elimination_request.rs`, `component_budget_reference.rs`, `consolidated_budget.rs`, `consolidated_budget_validation.rs`, `consolidation_basis.rs`, `consolidation_difference.rs`, `consolidation_evidence.rs`, `consolidation_hierarchy.rs`, `consolidation_mapping.rs`, `consolidation_scope.rs`, `elimination_reference.rs`, `intercompany_budget_reconciliation.rs`, `intercompany_budget_reference.rs`, `intercompany_expense_plan.rs`, `intercompany_funding_plan.rs`, `intercompany_revenue_plan.rs`, `reciprocal_budget_matching.rs`. The pinned owner design declares `src/consolidation/mod.rs` at line 2116.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Projected statements stay distinct from financial actuals. Consolidation and funding references do not create new source transactions. Separate operating vs cash timing and disallow combining currencies without an independently qualified dated rate. Expose declared child interfaces: `budget_aggregation.rs`, `budget_elimination_request.rs`, `component_budget_reference.rs`, `consolidated_budget.rs`, `consolidated_budget_validation.rs`, `consolidation_basis.rs`, `consolidation_difference.rs`, `consolidation_evidence.rs`, `consolidation_hierarchy.rs`, `consolidation_mapping.rs`, `consolidation_scope.rs`, `elimination_reference.rs`, `intercompany_budget_reconciliation.rs`, `intercompany_budget_reference.rs`, `intercompany_expense_plan.rs`, `intercompany_funding_plan.rs`, `intercompany_revenue_plan.rs`, `reciprocal_budget_matching.rs`. Importing them does not authorize a mutation. Verify the declared composition of these previously qualified child contracts: `budget_aggregation.rs`, `budget_elimination_request.rs`, `component_budget_reference.rs`, `consolidated_budget.rs`, `consolidated_budget_validation.rs`, `consolidation_basis.rs`, `consolidation_difference.rs`, `consolidation_evidence.rs`, `consolidation_hierarchy.rs`, `consolidation_mapping.rs`, `consolidation_scope.rs`, `elimination_reference.rs`, `intercompany_budget_reconciliation.rs`, `intercompany_budget_reference.rs`, `intercompany_expense_plan.rs`, `intercompany_funding_plan.rs`, `intercompany_revenue_plan.rs`, `reciprocal_budget_matching.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified component plans and explicit FX/period assumptions
   ↓
Src Consolidation interface composition
   ↓
projected statements and management review
~~~

# Scalability

No semantic limit is imposed on eligible consolidation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ComponentMissing`, `QuoteUnavailable`, `ProjectionCycle`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BudgetComponentId`, `Edition`, `Period`, `Scope`, `OriginalCurrency`, `QuoteRef`, `Amount`, `ProjectionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD 100 and EUR 100 remain a currency basket. A qualified rate 1.20 USD/EUR yields a USD 220 projected view with originals retained and no movement or posting. For this module, compare closure over `budget_aggregation.rs`, `budget_elimination_request.rs`, `component_budget_reference.rs`, `consolidated_budget.rs`, `consolidated_budget_validation.rs`, `consolidation_basis.rs`, `consolidation_difference.rs`, `consolidation_evidence.rs`, `consolidation_hierarchy.rs`, `consolidation_mapping.rs`, `consolidation_scope.rs`, `elimination_reference.rs`, `intercompany_budget_reconciliation.rs`, `intercompany_budget_reference.rs`, `intercompany_expense_plan.rs`, `intercompany_funding_plan.rs`, `intercompany_revenue_plan.rs`, `reciprocal_budget_matching.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
