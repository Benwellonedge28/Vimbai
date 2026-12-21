# Ownership

This file owns the actual watermark verification fixture for Budgeting `tests/actuals`. The planned target `tests/actuals/actual_watermark.rs` appears in the [pinned master](../../BUDGETING-DESIGN.md) at pinned source line 3433.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Actuals must retain source accounting basis, secure scope and exact receipt reference when posting is required. No forecast, payment instruction, caller-supplied figure or partial observation may silently become an actual. Advance complete coverage only through contiguous qualified owner observations; the newest tag alone is not enough.

A source watermark advances only for committed and fully covered actual observations; an interrupted read cannot advance it over an unobserved row.

# Integration

```text
Accounting actuals and ledger receipt evidence
   ↓
actual watermark
   ↓
budget comparison and qualified projections
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible actual watermark work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActualUnverified`, `CoverageMissing`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `ActualSnapshot`, `SourceRecordId`, `Currency`, `AsOf`, `PostingReceipt`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Start at sequence 40 then deliver 41 and 43 with 42 pending. Advance only through 41 and mark the comparison incomplete. Receiving 42 later permits advance to 43 without replaying 41.

Shared acceptance context: Apply [B](../../BUDGETING-ACCEPTANCE-154.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
