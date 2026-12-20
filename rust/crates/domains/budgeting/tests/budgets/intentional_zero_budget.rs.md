<!-- Intentional Zero Budget; planned design only, no implementation claimed. -->

# Ownership

This file owns the intentional zero budget verification fixture for Budgeting `tests/budgets`. The pinned owner design declares `tests/budgets/intentional_zero_budget.rs` at line 3393.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Line identity uses stable qualified dimensions, not account label alone. Draft, approved and operative versions are distinct. Exact zero is a permissible planned value and differs from absent or invalid; publish no version before scope and required approvals qualify. Use an isolated scoped fixture for intentional zero budget. Assert exact input and output status, receipt owner and whether the configured backend qualified; absence of evidence is never a pass.

# Integration

~~~text
qualified planning requests and approved fiscal/Book references
   ↓
Intentional Zero Budget
   ↓
versioned budget definitions and readers
~~~

# Scalability

No semantic limit is imposed on eligible intentional zero budget work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidScope`, `ApprovalMissing`, `VersionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BudgetId`, `LineId`, `Scope`, `Edition`, `Currency`, `Period`, `DimensionKeys`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two lines share an account but use different department IDs. Both remain retrievable and a USD 0.00 line stays explicit after an approved revision. For the intentional zero budget boundary, assert the named invariant without changing owner state; record missing coverage separately.
