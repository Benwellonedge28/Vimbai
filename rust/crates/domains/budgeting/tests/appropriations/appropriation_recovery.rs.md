# Ownership

This file owns the appropriation recovery verification fixture for Budgeting `tests/appropriations`. The planned target `tests/appropriations/appropriation_recovery.rs` appears in the [pinned master](../../BUDGETING-DESIGN.md) at pinned source line 3410.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Budgeting alone owns available quantities. Under the configured model, available equals approved less active commitments and accepted spending; converting a commitment to spend must consume the same reservation, not reduce availability again. Exceptions require independently approved evidence. A budget control receipt never proves expenditure recognition or settlement. Use an isolated scoped fixture for appropriation recovery. Assert exact input and output status, receipt owner and whether the configured backend qualified; absence of evidence is never a pass.

Recover a committed original appropriation by same operation key when response disappears; do not issue a second ledger-affecting command.

# Integration

```text
approved plan or qualified authority and original operation
   ↓
appropriation recovery
   ↓
Budgeting durable quantitative controls
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible appropriation recovery work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `LimitExceeded`, `InsufficientCommitment`, `AuthorityExpired`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `AuthorityEdition`, `AppropriationId`, `ExpectedRevision`, `Currency`, `Approved`, `Reserved`, `Spent`, `OutcomeReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Commit reference A1 USD50 then suppress its acknowledgment. Query A1 and compare exact receipt; replay A1 unchanged and assert one appropriation record plus unchanged USD50.

Shared acceptance context: Apply [C](../../BUDGETING-ACCEPTANCE-154.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
