<!-- Src Planning Operational module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named operational module interfaces, including `operational_plan.rs`, `resource_plan.rs`, `short_term_plan.rs`, `spending_plan.rs`. The pinned owner design declares `src/planning/operational/mod.rs` at line 642.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Projected statements stay distinct from financial actuals. Consolidation and funding references do not create new source transactions. Separate operating vs cash timing and disallow combining currencies without an independently qualified dated rate. Expose declared child interfaces: `operational_plan.rs`, `resource_plan.rs`, `short_term_plan.rs`, `spending_plan.rs`. Importing them does not authorize a mutation. Expose each previously verified child interface only in its declared role: `operational_plan.rs`, `resource_plan.rs`, `short_term_plan.rs`, `spending_plan.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified component plans and explicit FX/period assumptions
   ↓
Src Planning Operational module boundary
   ↓
projected statements and management review
~~~

# Scalability

No semantic limit is imposed on eligible planning / operational module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ComponentMissing`, `QuoteUnavailable`, `ProjectionCycle`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BudgetComponentId`, `Edition`, `Period`, `Scope`, `OriginalCurrency`, `QuoteRef`, `Amount`, `ProjectionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD 100 and EUR 100 remain a currency basket. A qualified rate 1.20 USD/EUR yields a USD 220 projected view with originals retained and no movement or posting. In a synthetic composition fixture, import each previously qualified child (`operational_plan.rs`, `resource_plan.rs`, `short_term_plan.rs`, `spending_plan.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
