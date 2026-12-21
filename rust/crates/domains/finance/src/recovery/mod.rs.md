<!-- Recovery module composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the recovery module surface contract for Finance `recovery`. The pinned owner design declares `src/recovery/mod.rs` at line 1930.

# Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

# Invariants

Scoped original identity governs restore and retry; an older replica cannot replace observed inputs, resume a rejected write, or inherit authorization. Expose only the mapped local interfaces: `checkpoint_binding.rs`, `incomplete_financial_operation.rs`, `interrupted_approval.rs`, `interrupted_calculation.rs`, `interrupted_commitment.rs`, `interrupted_plan_revision.rs`, `reconciliation.rs`, `recovery_plan.rs`, `uncertain_execution.rs`, `verification.rs`. Importing the module makes no provider call and records no financial effect. Verify these unchanged named child design contracts: `checkpoint_binding.rs`, `incomplete_financial_operation.rs`, `interrupted_approval.rs`, `interrupted_calculation.rs`, `interrupted_commitment.rs`, `interrupted_plan_revision.rs`, `reconciliation.rs`, `recovery_plan.rs`, `uncertain_execution.rs`, `verification.rs`. This composition does not create a new owner or promote a partial result.

# Integration

~~~text
versioned source and durable operation checkpoints
   ↓
Recovery module composition
   ↓
safe replay and migration owners
~~~

# Scalability

No semantic limit is imposed on eligible recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `original_operation_id`, `writer_epoch`, `scope_ref`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Lose acknowledgement after a durable plan revision; resuming by operation ID returns the saved revision without adding a duplicate. Exercise `checkpoint_binding.rs`, `incomplete_financial_operation.rs`, `interrupted_approval.rs`, `interrupted_calculation.rs`, `interrupted_commitment.rs`, `interrupted_plan_revision.rs`, `reconciliation.rs`, `recovery_plan.rs`, `uncertain_execution.rs`, `verification.rs` with an isolated module reader: require the same scoped results as the child fixtures and leave unavailable prerequisites incomplete. Import alone causes no source write.
