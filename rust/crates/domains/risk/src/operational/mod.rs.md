# Ownership

This file owns the operational module surface contract for Risk `operational`. The planned target `src/operational/mod.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 528.

Exact planned location: [pinned master](../../RISK-DESIGN.md) line 528; design only, not implementation or execution evidence.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Separate reviewed business observations from conclusions. Do not infer legal compliance, causal impact or approval from a classification label or missed evidence. Expose the mapped local interfaces: `business_disruption_risk.rs`, `control_failure_risk.rs`, `execution_risk.rs`, `human_error_risk.rs`, `operational_loss_reference.rs`, `operational_risk.rs`, `operational_risk_monitoring.rs`, `people_risk.rs`, `process_risk.rs`, `systems_risk.rs`, `transaction_processing_risk.rs`. Importing the module commits nothing and changes no authority.

Reconciliation rule: Operational risk observations distinguish reported disruption and independently observed loss. Exact direct child contracts: `business_disruption_risk.rs`, `control_failure_risk.rs`, `execution_risk.rs`, `human_error_risk.rs`, `operational_loss_reference.rs`, `operational_risk.rs`, `operational_risk_monitoring.rs`, `people_risk.rs`, `process_risk.rs`, `systems_risk.rs`, `transaction_processing_risk.rs`.

# Integration

```text
authorized business and impact observations
   ↓
operational module surface
   ↓
scoped qualitative review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible operational module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceIncomplete`, `ClassificationUnqualified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_event_id`, `classification_ref`, `scope_id`, `scenario_basis`, `evidence_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Incident descriptor I1 reports delay with no loss evidence; output delay observed and loss unspecified.

Apply [R03](../../RISK-ACCEPTANCE-171.md#r03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
