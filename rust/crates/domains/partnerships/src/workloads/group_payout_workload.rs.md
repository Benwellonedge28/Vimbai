# Ownership

This file owns the group payout workload contract for Partnerships `workloads`. The planned target `src/workloads/group_payout_workload.rs` appears in the [pinned master](../../PARTNERSHIPS-DESIGN.md) at source line 2517.

# Does not own

This file does not own Book membership grants, Accounting recognition, ledger posting or transfer of money. It does not issue legal or tax determinations.

# Invariants

Keep original identity and evidence across interruptions; restored state is read-only until fresh authority and crosswalk verification succeed. For group payout workload, match original intent, counterparty scope, purpose, currency and exact amount; allow only independent receipt evidence to confirm application, and keep any remainder visible.

A workload projection counts record review progress independently of the amounts and confirmation status in those records.

# Integration

```text
versioned legacy records and original operation evidence
   ↓
group payout workload
   ↓
storage adapter, recovery and migration review
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible group payout workload work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceLinkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_revision`, `original_operation_id`, `writer_epoch`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A batch has two reviewed requests and one pending receipt check; progress counts two reviews and does not mark two payouts complete.

Apply [P08](../../PARTNERSHIPS-ACCEPTANCE-165.md#p08) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
