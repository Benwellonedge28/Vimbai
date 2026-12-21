<!-- Src Evidence module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named evidence module interfaces, including `allocation_evidence.rs`, `allocation_history.rs`, `appropriation_history.rs`, `approval_evidence.rs`, `assumption_evidence.rs`, `assumption_history.rs`, `budget_evidence.rs`, `budget_history.rs`, `budget_line_history.rs`, `commitment_evidence.rs`, `commitment_history.rs`, `effective_time_query.rs`, `evidence_manifest.rs`, `expenditure_evidence.rs`, `forecast_evidence.rs`, `forecast_history.rs`, `historical_reconstruction.rs`, `model_execution_evidence.rs`, `recorded_time_query.rs`. The pinned owner design declares `src/evidence/mod.rs` at line 2528.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Approval, current grant, consumption and financial posting are separate checks. Evidence refers to an exact scoped source revision. A workflow status or valid checksum does not certify actuals, payout or compliance. Expose declared child interfaces: `allocation_evidence.rs`, `allocation_history.rs`, `appropriation_history.rs`, `approval_evidence.rs`, `assumption_evidence.rs`, `assumption_history.rs`, `budget_evidence.rs`, `budget_history.rs`, `budget_line_history.rs`, `commitment_evidence.rs`, `commitment_history.rs`, `effective_time_query.rs`, `evidence_manifest.rs`, `expenditure_evidence.rs`, `forecast_evidence.rs`, `forecast_history.rs`, `historical_reconstruction.rs`, `model_execution_evidence.rs`, `recorded_time_query.rs`. Importing them does not authorize a mutation. Expose each previously verified child interface only in its declared role: `allocation_evidence.rs`, `allocation_history.rs`, `appropriation_history.rs`, `approval_evidence.rs`, `assumption_evidence.rs`, `assumption_history.rs`, `budget_evidence.rs`, `budget_history.rs`, `budget_line_history.rs`, `commitment_evidence.rs`, `commitment_history.rs`, `effective_time_query.rs`, `evidence_manifest.rs`, `expenditure_evidence.rs`, `forecast_evidence.rs`, `forecast_history.rs`, `historical_reconstruction.rs`, `model_execution_evidence.rs`, `recorded_time_query.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved scope, policy and source results
   ↓
Src Evidence module boundary
   ↓
qualified control review and owner ports
~~~

# Scalability

No semantic limit is imposed on eligible evidence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `OwnerEvidenceMissing`, `ReceiptMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DecisionRef`, `PolicyEdition`, `Scope`, `SourceRef`, `CommandRevision`, `ReceiptKind`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Approve budget edition R1, then change an amount under R2. R1 cannot admit R2, and the existing Accounting statement is unchanged. In a synthetic composition fixture, import each previously qualified child (`allocation_evidence.rs`, `allocation_history.rs`, `appropriation_history.rs`, `approval_evidence.rs`, `assumption_evidence.rs`, `assumption_history.rs`, `budget_evidence.rs`, `budget_history.rs`, `budget_line_history.rs`, `commitment_evidence.rs`, `commitment_history.rs`, `effective_time_query.rs`, `evidence_manifest.rs`, `expenditure_evidence.rs`, `forecast_evidence.rs`, `forecast_history.rs`, `historical_reconstruction.rs`, `model_execution_evidence.rs`, `recorded_time_query.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
