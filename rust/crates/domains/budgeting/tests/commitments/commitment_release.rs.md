# Ownership

This file owns the commitment release verification fixture for Budgeting `tests/commitments`. The planned target `tests/commitments/commitment_release.rs` appears in the [pinned master](../../BUDGETING-DESIGN.md) at pinned source line 3418.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Budgeting alone owns available quantities. Under the configured model, available equals approved less active commitments and accepted spending; converting a commitment to spend must consume the same reservation, not reduce availability again. Exceptions require independently approved evidence. A budget control receipt never proves expenditure recognition or settlement. Use an isolated scoped fixture for commitment release. Assert exact input and output status, receipt owner and whether the configured backend qualified; absence of evidence is never a pass.

Release only the unliquidated portion under the matching original commitment; do not undo previous liquidation or ledger proof.

# Integration

```text
approved plan or qualified authority and original operation
   ↓
commitment release
   ↓
Budgeting durable quantitative controls
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible commitment release work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `LimitExceeded`, `InsufficientCommitment`, `AuthorityExpired`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `AuthorityEdition`, `AppropriationId`, `ExpectedRevision`, `Currency`, `Approved`, `Reserved`, `Spent`, `OutcomeReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Reserve USD100, liquidate USD30 then release USD70. Assert active remainder USD0, released USD70 and liquidated USD30 unchanged on replay.

Shared acceptance context: Apply [C](../../BUDGETING-ACCEPTANCE-154.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
