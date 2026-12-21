<!-- Budgeting retained earnings projection contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the retained earnings projection contract for Budgeting `projected_balance_sheet`. The planned target `src/projected_balance_sheet/retained_earnings_projection.rs` appears in the pinned master at source line 901.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

# Invariants

Projected statements stay distinct from financial actuals. Consolidation and funding references do not create new source transactions. Separate operating vs cash timing and disallow combining currencies without an independently qualified dated rate. Label retained earnings projection as planned or derived; freeze inputs and approved method. Do not substitute estimated value for qualified actual or fabricate uncertainty.

# Integration

~~~text
qualified component plans and explicit FX/period assumptions
   ↓
Budgeting retained earnings projection contract
   ↓
projected statements and management review
~~~

# Scalability

No semantic limit is imposed on eligible retained earnings projection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ComponentMissing`, `QuoteUnavailable`, `ProjectionCycle`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BudgetComponentId`, `Edition`, `Period`, `Scope`, `OriginalCurrency`, `QuoteRef`, `Amount`, `ProjectionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** USD 100 and EUR 100 remain a currency basket. A qualified rate 1.20 USD/EUR yields a USD 220 projected view with originals retained and no movement or posting. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for retained earnings projection from another Book or owner revision. The current retained earnings projection evidence must not qualify, even with equal values; neither record is rewritten.
