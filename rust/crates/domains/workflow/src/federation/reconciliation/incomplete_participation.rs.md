<!-- Incomplete Participation typed evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the incomplete participation contract for Workflow `federation/reconciliation`. The pinned owner design declares `src/federation/reconciliation/incomplete_participation.rs` at line 2250.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Use bounded native concurrency with structured lifetime and fencing. Offline actions are provisional. A checkpoint or agreement does not grant broader permission or prove owner effect; release local guards before owner lookup. Carry incomplete participation as an explicit federation / reconciliation record within approved scope, keeping planned, acknowledged and independently applied states separate.

# Integration

~~~text
qualified admission, checkpoint and current worker scope
   ↓
Incomplete Participation typed evidence
   ↓
bounded workflow orchestration and recovery
~~~

# Scalability

No semantic limit is imposed on eligible incomplete participation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `BudgetExceeded`, `ResumeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RunId`, `OperationId`, `Scope`, `Fence`, `Partition`, `Checkpoint`, `OwnerReceipt`, `ResourceBudget`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. After worker replacement, stale epoch cannot write. Current worker resolves original operation; an offline owner with revoked grant cannot resume effect. Preserve last verified checkpoint. For this typed boundary: Use three eligible synthetic rows in two pages for `Scope` A. Query the second page using the original `Checkpoint`; with explicitly different scope B, return a typed mismatch with no rows. Use a local synthetic fixture; observe no source writes.
