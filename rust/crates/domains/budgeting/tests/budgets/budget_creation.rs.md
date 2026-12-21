# Ownership

This file owns the budget creation verification fixture for Budgeting `tests/budgets`. The planned target `tests/budgets/budget_creation.rs` appears in the [pinned master](../../BUDGETING-DESIGN.md) at pinned source line 3391.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Line identity uses stable qualified dimensions, not account label alone. Draft, approved and operative versions are distinct. Exact zero is a permissible planned value and differs from absent or invalid; publish no version before scope and required approvals qualify. Use an isolated scoped fixture for budget creation. Assert exact input and output status, receipt owner and whether the configured backend qualified; absence of evidence is never a pass.

Budget registration uses scoped line identities and effective revision; same display label does not collapse two cost objects.

# Integration

```text
qualified planning requests and approved fiscal/Book references
   ↓
budget creation
   ↓
versioned budget definitions and readers
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible budget creation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidScope`, `ApprovalMissing`, `VersionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BudgetId`, `LineId`, `Scope`, `Edition`, `Currency`, `Period`, `DimensionKeys`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Create budget B with two approved USD lines both labelled Office but dimension IDs D1 and D2 and distinct amounts. Assert two exact named lines and immutable distinct IDs in the resulting record.

Shared acceptance context: Apply [A](../../BUDGETING-ACCEPTANCE-154.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
