# Ownership

This file owns the risk integration module surface contract for Banking `risk_integration`. The planned target `src/risk_integration/mod.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 2329.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Preserve original legacy states and IDs. No fake balances, unconfirmed completion, or inferred fraud may be promoted from a label. A signal remains non-executing; ambiguous migration is stopped. Expose declared child interfaces: `banking_concentration_reference.rs`, `banking_requirement_reference.rs`, `compliance_evidence.rs`, `compliance_exception_reference.rs`, `counterparty_risk_reference.rs`, `customer_due_diligence_reference.rs`, `fraud_signal_reference.rs`, `institution_exposure_reference.rs`, `institution_licence_reference.rs`, `liquidity_risk_reference.rs`, `operational_risk_signal.rs`, `regulatory_reporting_reference.rs`, `risk_assessment_reference.rs`, `sanctions_assessment_reference.rs`, `transaction_monitoring_reference.rs`. Import is inert and cannot approve or move money.

# Integration

```text
verified scoped historical records or derived signals
   ↓
risk integration module surface
   ↓
qualification and operator review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible risk integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `SignalUnverified`, `MappingAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceId`, `LegacyEdition`, `Scope`, `MappingEdition`, `Snapshot`, `Coverage`, `ObservedStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [J](../../BANKING-ACCEPTANCE-157.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/banking/BANKING-DESIGN.md#L2329) declares this planned module, not an active implementation. Extend [J](../../BANKING-ACCEPTANCE-157.md#j) using isolated synthetic fixtures only.

Equal totals with wrong scoped account links fail cutover and are excluded from qualified risk inputs; original observation remains readable.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
