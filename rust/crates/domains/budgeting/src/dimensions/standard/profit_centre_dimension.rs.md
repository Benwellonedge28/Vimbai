<!-- Budgeting profit centre dimension contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the profit centre dimension contract for Budgeting `dimensions/standard`. The planned target `src/dimensions/standard/profit_centre_dimension.rs` appears in the pinned master at source line 502.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

# Invariants

Line identity uses stable qualified dimensions, not account label alone. Draft, approved and operative versions are distinct. Exact zero is a permissible planned value and differs from absent or invalid; publish no version before scope and required approvals qualify. Keep profit centre dimension attached to the named dimensions / standard record and its scoped validity; distinguish missing, requested, accepted and independently verified.

# Integration

~~~text
qualified planning requests and approved fiscal/Book references
   ↓
Budgeting profit centre dimension contract
   ↓
versioned budget definitions and readers
~~~

# Scalability

No semantic limit is imposed on eligible profit centre dimension work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidScope`, `ApprovalMissing`, `VersionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BudgetId`, `LineId`, `Scope`, `Edition`, `Currency`, `Period`, `DimensionKeys`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two lines share an account but use different department IDs. Both remain retrievable and a USD 0.00 line stays explicit after an approved revision. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for profit centre dimension from another Book or owner revision. The current profit centre dimension evidence must not qualify, even with equal values; neither record is rewritten.
