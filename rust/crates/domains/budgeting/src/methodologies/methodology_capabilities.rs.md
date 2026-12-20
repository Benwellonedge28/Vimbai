<!-- Budgeting methodology capabilities contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the methodology capabilities contract for Budgeting `methodologies`. The planned target `src/methodologies/methodology_capabilities.rs` appears in the pinned master at source line 604.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

# Invariants

Line identity uses stable qualified dimensions, not account label alone. Draft, approved and operative versions are distinct. Exact zero is a permissible planned value and differs from absent or invalid; publish no version before scope and required approvals qualify. Keep methodology capabilities attached to the named methodologies record and its scoped validity; distinguish missing, requested, accepted and independently verified.

# Integration

~~~text
qualified planning requests and approved fiscal/Book references
   ↓
Budgeting methodology capabilities contract
   ↓
versioned budget definitions and readers
~~~

# Scalability

No semantic limit is imposed on eligible methodology capabilities work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidScope`, `ApprovalMissing`, `VersionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BudgetId`, `LineId`, `Scope`, `Edition`, `Currency`, `Period`, `DimensionKeys`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two lines share an account but use different department IDs. Both remain retrievable and a USD 0.00 line stays explicit after an approved revision. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for methodology capabilities from another Book or owner revision. The current methodology capabilities evidence must not qualify, even with equal values; neither record is rewritten.
