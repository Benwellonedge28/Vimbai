# Ownership

This file owns the offline module surface contract for Taxation `offline`. The planned target `src/offline/mod.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 2717.

Exact planned location: [pinned master](../../TAXATION-DESIGN.md) line 2717; design only, not implementation or execution evidence.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

No duplicate effects. Preserve original return/assessment, taxpayer, jurisdiction, currency and exact source. Offline authority is provisional before current qualification; resolve by original ID after uncertain result. Matching totals are not valid migration if taxpayer identifiers differ. Expose mapped local interfaces: `cached_authority_evidence.rs`, `deferred_submission.rs`, `legislation_freshness.rs`, `local_rate_resolution.rs`, `local_return_preparation.rs`, `local_tax_assessment.rs`, `local_tax_determination.rs`, `local_tax_package.rs`, `local_tax_position.rs`, `offline_reconciliation.rs`, `offline_tax_context.rs`, `provisional_determination.rs`, `synchronisation_binding.rs`. Importing them does not activate policy or perform an external action.

Reconciliation rule: Offline draft record remains distinct from validated and accepted filing record and retains exact historical version. Exact direct child contracts: `cached_authority_evidence.rs`, `deferred_submission.rs`, `legislation_freshness.rs`, `local_rate_resolution.rs`, `local_return_preparation.rs`, `local_tax_assessment.rs`, `local_tax_determination.rs`, `local_tax_package.rs`, `local_tax_position.rs`, `offline_reconciliation.rs`, `offline_tax_context.rs`, `provisional_determination.rs`, `synchronisation_binding.rs`.

# Integration

```text
original scoped operation, policy revision and qualified receipt
   ↓
offline module surface
   ↓
recoverable tax observations and cutover
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible offline module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `MigrationBlocked`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `ExpectedRevision`, `PackageEdition`, `ReceiptRef`, `Outcome`, `CutoverState`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Draft D1 created offline and D2 edited later, keep both revisions and no submission status inferred.

Apply [J](../../TAXATION-ACCEPTANCE-162.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
