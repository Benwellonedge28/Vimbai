<!-- Budgeting balance sheet component contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the balance sheet component contract for Budgeting `master_budget/financial`. The planned target `src/master_budget/financial/balance_sheet_component.rs` appears in the pinned master at source line 825.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

# Invariants

Projected statements stay distinct from financial actuals. Consolidation and funding references do not create new source transactions. Separate operating vs cash timing and disallow combining currencies without an independently qualified dated rate. Keep balance sheet component attached to the named master budget / financial record and its scoped validity; distinguish missing, requested, accepted and independently verified.

# Integration

~~~text
qualified component plans and explicit FX/period assumptions
   ↓
Budgeting balance sheet component contract
   ↓
projected statements and management review
~~~

# Scalability

No semantic limit is imposed on eligible balance sheet component work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ComponentMissing`, `QuoteUnavailable`, `ProjectionCycle`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BudgetComponentId`, `Edition`, `Period`, `Scope`, `OriginalCurrency`, `QuoteRef`, `Amount`, `ProjectionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** USD 100 and EUR 100 remain a currency basket. A qualified rate 1.20 USD/EUR yields a USD 220 projected view with originals retained and no movement or posting. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for balance sheet component from another Book or owner revision. The current balance sheet component evidence must not qualify, even with equal values; neither record is rewritten.
