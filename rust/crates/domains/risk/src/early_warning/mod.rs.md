# Ownership

This file owns the early warning module surface contract for Risk `early_warning`. The planned target `src/early_warning/mod.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 835.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Risk controls coordinate review and do not perform intrusive operations. Allegation, referral, remediation and proven effectiveness are distinct; unknown sampling cannot pass. Expose the mapped local interfaces: `concentration_warning.rs`, `control_failure_warning.rs`, `deterioration_detection.rs`, `emerging_risk_detection.rs`, `exposure_warning.rs`, `stale_assessment_warning.rs`, `warning_explanation.rs`, `warning_rule.rs`, `warning_signal.rs`. Importing the module commits nothing and changes no authority.

Advisory record marks supplied rule edition and observed indicator and leaves decision status independent.

# Integration

```text
authorized case observation and independently verified control results
   ↓
early warning module surface
   ↓
risk treatment review and individual owning services
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible early warning module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ControlNotRun`, `TreatmentUnverified`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `case_id`, `control_edition`, `observation_id`, `treatment_ref`, `completion_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Rule R1 references observation O1 while R2 references O2; same label does not merge the two advisory records.

Apply [R04](../../RISK-ACCEPTANCE-171.md#r04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
