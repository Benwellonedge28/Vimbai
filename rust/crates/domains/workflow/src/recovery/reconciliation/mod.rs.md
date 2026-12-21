<!-- Src Recovery Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `missing_receipt.rs`, `recovery_reconciliation.rs`. The pinned owner design declares `src/recovery/reconciliation/mod.rs` at line 2281.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Cancellation stops future uncommitted work; it cannot erase already applied effects. Any approved corrective action is a separate original-linked owned effect. Resolve unknown outcome before retry or compensation under current authority, and never speculate. Expose mapped local interfaces: `incomplete_subprocess.rs`, `inconsistent_join.rs`, `missing_receipt.rs`, `orphaned_task.rs`, `orphaned_token.rs`, `recovery_reconciliation.rs`, `uncertain_action.rs`. Importing a module is inert and gives no execution authority. Expose each previously verified child interface only in its declared role: `missing_receipt.rs`, `recovery_reconciliation.rs`. Importing the group dispatches no work.

# Integration

~~~text
original scoped operation and externally owned decision evidence
   ↓
Src Recovery Reconciliation module boundary
   ↓
durable recovery and controlled reversals
~~~

# Scalability

No semantic limit is imposed on eligible recovery / reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `CompensationBlocked`, `CancellationPending`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `StepId`, `Scope`, `ExpectedRevision`, `CompensationPolicy`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Owner commits once then reply lost; query original receipt before retry. Cancellation records what remains applied, and no automatic reversal or financial write occurs. In a synthetic composition fixture, import each previously qualified child (`missing_receipt.rs`, `recovery_reconciliation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
