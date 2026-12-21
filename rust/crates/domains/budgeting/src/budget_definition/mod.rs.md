<!-- Src Budget Definition module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named budget definition module interfaces, including `budget.rs`, `budget_amount.rs`, `budget_basis.rs`, `budget_category.rs`, `budget_currency.rs`, `budget_header.rs`, `budget_line.rs`, `budget_metadata.rs`, `budget_objective.rs`, `budget_owner.rs`, `budget_quantity.rs`, `budget_rate.rs`, `budget_scope.rs`. The pinned owner design declares `src/budget_definition/mod.rs` at line 442.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Line identity uses stable qualified dimensions, not account label alone. Draft, approved and operative versions are distinct. Exact zero is a permissible planned value and differs from absent or invalid; publish no version before scope and required approvals qualify. Expose declared child interfaces: `budget.rs`, `budget_amount.rs`, `budget_basis.rs`, `budget_category.rs`, `budget_currency.rs`, `budget_header.rs`, `budget_line.rs`, `budget_metadata.rs`, `budget_objective.rs`, `budget_owner.rs`, `budget_quantity.rs`, `budget_rate.rs`, `budget_scope.rs`, `lifecycle/`, `lines/`. Importing them does not authorize a mutation. Expose each previously verified child interface only in its declared role: `budget.rs`, `budget_amount.rs`, `budget_basis.rs`, `budget_category.rs`, `budget_currency.rs`, `budget_header.rs`, `budget_line.rs`, `budget_metadata.rs`, `budget_objective.rs`, `budget_owner.rs`, `budget_quantity.rs`, `budget_rate.rs`, `budget_scope.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified planning requests and approved fiscal/Book references
   ↓
Src Budget Definition module boundary
   ↓
versioned budget definitions and readers
~~~

# Scalability

No semantic limit is imposed on eligible budget definition module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidScope`, `ApprovalMissing`, `VersionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BudgetId`, `LineId`, `Scope`, `Edition`, `Currency`, `Period`, `DimensionKeys`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two lines share an account but use different department IDs. Both remain retrievable and a USD 0.00 line stays explicit after an approved revision. In a synthetic composition fixture, import each previously qualified child (`budget.rs`, `budget_amount.rs`, `budget_basis.rs`, `budget_category.rs`, `budget_currency.rs`, `budget_header.rs`, `budget_line.rs`, `budget_metadata.rs`, `budget_objective.rs`, `budget_owner.rs`, `budget_quantity.rs`, `budget_rate.rs`, `budget_scope.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
