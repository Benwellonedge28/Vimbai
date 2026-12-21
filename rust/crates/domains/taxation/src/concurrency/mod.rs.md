# Ownership

This file owns the concurrency module surface contract for Taxation `concurrency`. The planned target `src/concurrency/mod.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 2795.

Exact repository placement verified against pinned master line 2795; planned design only, not implementation evidence.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

No duplicate effects. Preserve original return/assessment, taxpayer, jurisdiction, currency and exact source. Offline authority is provisional before current qualification; resolve by original ID after uncertain result. Matching totals are not valid migration if taxpayer identifiers differ. Expose mapped local interfaces: `adjustment_identity_guard.rs`, `assessment_revision_guard.rs`, `conflict_classification.rs`, `credit_utilisation_guard.rs`, `determination_guard.rs`, `expected_version.rs`, `filing_identity_guard.rs`, `legislation_activation_guard.rs`, `loss_utilisation_guard.rs`, `operation_identity.rs`, `rate_revision_guard.rs`, `reconciliation_binding.rs`, `return_revision_guard.rs`, `settlement_identity_guard.rs`, `taxable_event_guard.rs`. Importing them does not activate policy or perform an external action.

Reconciliation rule: Preserve exact operation identity and unresolved source observation rather than labeling candidate transitions completed. Direct owner-local children: operation_identity.rs, expected_version.rs, determination_guard.rs, taxable_event_guard.rs, rate_revision_guard.rs, legislation_activation_guard.rs, assessment_revision_guard.rs, credit_utilisation_guard.rs, loss_utilisation_guard.rs, return_revision_guard.rs, filing_identity_guard.rs, settlement_identity_guard.rs, adjustment_identity_guard.rs, conflict_classification.rs, reconciliation_binding.rs.

# Integration

```text
original scoped operation, policy revision and qualified receipt
   ↓
concurrency module surface
   ↓
recoverable tax observations and cutover
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible concurrency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `MigrationBlocked`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `ExpectedRevision`, `PackageEdition`, `ReceiptRef`, `Outcome`, `CutoverState`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two copies of the same descriptor differ in expected version; retain first confirmed state and reject stale collision without changing ledger.

Apply [J](../../TAXATION-ACCEPTANCE-162.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
