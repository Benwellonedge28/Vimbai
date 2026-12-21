# Ownership

This file owns the borrowing ceiling correctness verification fixture for Public Finance `tests/property`. Planned target `tests/property/borrowing_ceiling_correctness.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at pinned source line 4176. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Atomic owner qualification is required for effects and idempotency. An offline approval or sync acknowledgement is provisional until the current fenced writer, period and authority are confirmed. A lost reply must resolve by original operation; no automatic money movement. Use authorized synthetic fiscal records for borrowing ceiling correctness; vary replays, scope mismatch and evidence loss. Verify exact eligible states and absence of duplicated effects.

Treat a ceiling as organization-supplied bookkeeping evidence, not permission or an instruction to borrow. Compare eligible aggregate obligations to exact ceiling and compatible currency hierarchy.

# Integration

```text
original scoped operation and qualified owner effect evidence
   ↓
borrowing ceiling correctness
   ↓
durable fiscal coordination and replay
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible borrowing ceiling correctness inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `OutcomeUnknown`, `AuthorityRevoked`, `RevisionConflict`, `RestoreBlocked`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `AuthorityEdition`, `FiscalPeriod`, `CommitReceipt`, `OriginSequence`, `Outcome`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): For a test cap USD100 and qualified commitments USD90 plus USD10, report exact capacity zero. Compare one cent beyond or mismatched EUR scope and verify no qualifying headroom; no borrowing action in fixture.

Original acceptance context: Apply [Q](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#q) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
