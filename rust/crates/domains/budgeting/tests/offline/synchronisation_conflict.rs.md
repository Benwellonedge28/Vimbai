# Ownership

This file owns the synchronisation conflict verification fixture for Budgeting `tests/offline`. The planned target `tests/offline/synchronisation_conflict.rs` appears in the [pinned master](../../BUDGETING-DESIGN.md) at pinned source line 3482.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Atomic amount change and idempotent outcome are required. Provisional offline requests do not spend usable authority; sync ACK is not commit. Resolve unknown outcome by original ID before retry, and use scoped revisions/consistent snapshots. Use an isolated scoped fixture for synchronisation conflict. Assert exact input and output status, receipt owner and whether the configured backend qualified; absence of evidence is never a pass.

Merge only nonconflicting budget operations with stable IDs and same authorized base. Do not treat acknowledgment or simultaneous equal totals as proof of reconciliation.

# Integration

```text
original scoped operation and qualified owner receipts
   ↓
synchronisation conflict
   ↓
durable control records and projections
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible synchronisation conflict work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `AuthorityRevoked`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `OwnerSequence`, `Fence`, `Watermark`, `CommitReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Offline branch reserves USD60 on a USD100 line while owner has separately committed USD70. Reject apply after reading current owner capacity USD30; preserve original offline intent and no partial hold.

Shared acceptance context: Apply [H](../../BUDGETING-ACCEPTANCE-154.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
