# Ownership

This file owns the missing actual verification fixture for Budgeting `tests/actuals`. The planned target `tests/actuals/missing_actual.rs` appears in the [pinned master](../../BUDGETING-DESIGN.md) at pinned source line 3430.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Actuals must retain source accounting basis, secure scope and exact receipt reference when posting is required. No forecast, payment instruction, caller-supplied figure or partial observation may silently become an actual. Use an isolated scoped fixture for missing actual. Assert exact input and output status, receipt owner and whether the configured backend qualified; absence of evidence is never a pass.

Distinguish an absent qualified observation from an explicitly observed exact zero in results and denominator coverage.

# Integration

```text
Accounting actuals and ledger receipt evidence
   ↓
missing actual
   ↓
budget comparison and qualified projections
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible missing actual work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActualUnverified`, `CoverageMissing`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `ActualSnapshot`, `SourceRecordId`, `Currency`, `AsOf`, `PostingReceipt`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): For two budget lines with expected costs USD20 and USD30, supply observed USD0 only for the first. Require incomplete scope for the second and no complete combined variance total.

Shared acceptance context: Apply [B](../../BUDGETING-ACCEPTANCE-154.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
