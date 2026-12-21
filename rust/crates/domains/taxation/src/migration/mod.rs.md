# Ownership

This file owns the migration module surface contract for Taxation `migration`. The planned target `src/migration/mod.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 3178.

Exact planned location: [pinned master](../../TAXATION-DESIGN.md) line 3178; design only, not implementation or execution evidence.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

No duplicate effects. Preserve original return/assessment, taxpayer, jurisdiction, currency and exact source. Offline authority is provisional before current qualification; resolve by original ID after uncertain result. Matching totals are not valid migration if taxpayer identifiers differ. Expose mapped local interfaces: `duplicate_rate_resolution.rs`, `historical_determination_preservation.rs`, `ledger_reconciliation.rs`, `legacy_accounting_tax_rule.rs`, `legacy_adjustment.rs`, `legacy_compound_tax.rs`, `legacy_currency.rs`, `legacy_default_rate.rs`, `legacy_deferred_tax.rs`, `legacy_filed_status.rs`, `legacy_obligation.rs`, `legacy_paid_status.rs`, `legacy_registration.rs`, `legacy_report.rs`, `legacy_rounding.rs`, `legacy_strategy.rs`, `legacy_tax_rate.rs`, `legacy_tax_return.rs`, `legacy_tax_transaction.rs`, `legacy_timestamp.rs`, `legacy_withholding.rs`, `migration_receipt.rs`, `migration_validation.rs`. Importing them does not activate policy or perform an external action.

Reconciliation rule: Migration facade retains original legacy record labels alongside independently supplied qualified observations. Exact direct child contracts: `duplicate_rate_resolution.rs`, `historical_determination_preservation.rs`, `ledger_reconciliation.rs`, `legacy_accounting_tax_rule.rs`, `legacy_adjustment.rs`, `legacy_compound_tax.rs`, `legacy_currency.rs`, `legacy_default_rate.rs`, `legacy_deferred_tax.rs`, `legacy_filed_status.rs`, `legacy_obligation.rs`, `legacy_paid_status.rs`, `legacy_registration.rs`, `legacy_report.rs`, `legacy_rounding.rs`, `legacy_strategy.rs`, `legacy_tax_rate.rs`, `legacy_tax_return.rs`, `legacy_tax_transaction.rs`, `legacy_timestamp.rs`, `legacy_withholding.rs`, `migration_receipt.rs`, `migration_validation.rs`.

# Integration

```text
original scoped operation, policy revision and qualified receipt
   ↓
migration module surface
   ↓
recoverable tax observations and cutover
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `MigrationBlocked`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `ExpectedRevision`, `PackageEdition`, `ReceiptRef`, `Outcome`, `CutoverState`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An old row labels filed and paid but lacks receipts; history remains visible, no new qualified receipt is inferred.

Apply [J](../../TAXATION-ACCEPTANCE-162.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
