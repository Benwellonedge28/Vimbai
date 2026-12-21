# Ownership

This file owns the migration module surface contract for Treasury `migration`. The planned target `src/migration/mod.rs` appears in the [pinned master](../../TREASURY-DESIGN.md) at source line 1121.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Retain original records and exact units. Missing currency or ownership cannot be inferred from totals; keep historical behaviors under legacy flags and benchmark scoped synthetic data only. Expose declared child interfaces: `external_treasury_import.rs`, `legacy_cash_management.rs`, `legacy_cash_optimization.rs`, `legacy_debt_management.rs`, `legacy_foreign_exchange.rs`, `legacy_petty_cash.rs`, `legacy_sovereign_treasury.rs`, `legacy_treasury_analytics.rs`, `legacy_treasury_compliance.rs`, `legacy_treasury_management.rs`, `legacy_treasury_policy.rs`, `legacy_treasury_reporting.rs`, `legacy_treasury_risk.rs`, `migration_validation.rs`, `opening_balance_import.rs`, `precision_conversion.rs`. Import is inert and cannot approve or move money.

Facade keeps retained legacy source references and precision_conversion with migration_validation; equal totals do not replace matched mappings.

# Integration

```text
pinned legacy Treasury references and fixture workloads
   ↓
migration module surface
   ↓
qualified compatibility and performance review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `LegacyUnknown`, `IncompleteMeasure`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LegacyId`, `Scope`, `FiscalPeriod`, `Currency`, `Snapshot`, `MappingEdition`, `OriginalValue`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Legacy USD100 at period F1 and EUR100 at F2 cannot reconcile against swapped currency-period pairings; legacy reader stays active.

Apply [T](../../TREASURY-ACCEPTANCE-157.md#t) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
