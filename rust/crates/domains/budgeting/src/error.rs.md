# Ownership

This file owns the error contract for Budgeting `src`. The planned target `src/error.rs` appears in the [pinned master](../BUDGETING-DESIGN.md) at source line 245.

Exact planned location: [pinned master](../BUDGETING-DESIGN.md) line 245; design only, not implementation or execution evidence.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Line identity uses stable qualified dimensions, not account label alone. Draft, approved and operative versions are distinct. Exact zero is a permissible planned value and differs from absent or invalid; publish no version before scope and required approvals qualify. Keep error attached to the named src record and its scoped validity; distinguish missing, requested, accepted and independently verified.

Reconciliation rule: Error records preserve whether a budget amount is absent, invalid or independently measured zero; a failed calculation must not overwrite previous result.

# Integration

```text
qualified planning requests and approved fiscal/Book references
   ↓
error
   ↓
versioned budget definitions and readers
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible error work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidScope`, `ApprovalMissing`, `VersionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BudgetId`, `LineId`, `Scope`, `Edition`, `Currency`, `Period`, `DimensionKeys`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A previous result R1 remains visible when R2 records invalid basis, without replacing R1 by zero.

Apply [A](../BUDGETING-ACCEPTANCE-154.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
