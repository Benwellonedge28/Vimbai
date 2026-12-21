# Ownership

This file owns the migration module surface contract for Risk `migration`. The planned target `src/migration/mod.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 1101.

Exact planned location: [pinned master](../../RISK-DESIGN.md) line 1101; design only, not implementation or execution evidence.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Preserve evidence links and historical treatment decisions through migration. Restoring projection data does not grant access; repeated operations resolve by original scoped ID. Expose the mapped local interfaces: `external_risk_import.rs`, `legacy_compliance_risk_register.rs`, `legacy_credit_assessment.rs`, `legacy_fraud_assessment.rs`, `legacy_market_risk.rs`, `legacy_operational_risk.rs`, `legacy_regulatory_risk.rs`, `legacy_risk_return.rs`, `legacy_scoring_model.rs`, `legacy_tax_risk.rs`, `legacy_treasury_risk.rs`, `migration_validation.rs`, `precision_conversion.rs`. Importing the module commits nothing and changes no authority.

Reconciliation rule: Migrated historical risk records retain original source IDs, edition and missing evidence states. Exact direct child contracts: `external_risk_import.rs`, `legacy_compliance_risk_register.rs`, `legacy_credit_assessment.rs`, `legacy_fraud_assessment.rs`, `legacy_market_risk.rs`, `legacy_operational_risk.rs`, `legacy_regulatory_risk.rs`, `legacy_risk_return.rs`, `legacy_scoring_model.rs`, `legacy_tax_risk.rs`, `legacy_treasury_risk.rs`, `migration_validation.rs`, `precision_conversion.rs`.

# Integration

```text
versioned risk snapshots and approved migration decisions
   ↓
migration module surface
   ↓
safe restart and cutover owners
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `StaleSource`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `scope_ref`, `source_id`, `target_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Import R1 and R2 with equal display titles but distinct IDs; preserve both, no automatic merge.

Apply [R06](../../RISK-ACCEPTANCE-171.md#r06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
