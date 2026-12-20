<!-- Src Federation Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `conflicting_outcome.rs`, `federated_reconciliation.rs`. The pinned owner design declares `src/federation/reconciliation/mod.rs` at line 2248.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Use bounded native concurrency with structured lifetime and fencing. Offline actions are provisional. A checkpoint or agreement does not grant broader permission or prove owner effect; release local guards before owner lookup. Expose mapped local interfaces: `conflicting_outcome.rs`, `federated_dispute.rs`, `federated_reconciliation.rs`, `incomplete_participation.rs`. Importing a module is inert and gives no execution authority. Expose each previously verified child interface only in its declared role: `conflicting_outcome.rs`, `federated_reconciliation.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified admission, checkpoint and current worker scope
   ↓
Src Federation Reconciliation module boundary
   ↓
bounded workflow orchestration and recovery
~~~

# Scalability

No semantic limit is imposed on eligible federation / reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `BudgetExceeded`, `ResumeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RunId`, `OperationId`, `Scope`, `Fence`, `Partition`, `Checkpoint`, `OwnerReceipt`, `ResourceBudget`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. After worker replacement, stale epoch cannot write. Current worker resolves original operation; an offline owner with revoked grant cannot resume effect. Preserve last verified checkpoint. In a synthetic composition fixture, import each previously qualified child (`conflicting_outcome.rs`, `federated_reconciliation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
