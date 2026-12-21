# Ownership

This file owns the controls module surface contract for Risk `controls`. The planned target `src/controls/mod.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 781.

Exact planned location: [pinned master](../../RISK-DESIGN.md) line 781; design only, not implementation or execution evidence.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Risk controls coordinate review and do not perform intrusive operations. Allegation, referral, remediation and proven effectiveness are distinct; unknown sampling cannot pass. Expose the mapped local interfaces: `compensating_control.rs`, `control_design_assessment.rs`, `control_effectiveness.rs`, `control_failure.rs`, `control_gap.rs`, `control_reference.rs`, `control_testing_reference.rs`, `corrective_control.rs`, `detective_control.rs`, `preventive_control.rs`, `risk_control_mapping.rs`. Importing the module commits nothing and changes no authority.

Reconciliation rule: Control-review records distinguish planned control, observed review and independently proven effectiveness. Exact direct child contracts: `compensating_control.rs`, `control_design_assessment.rs`, `control_effectiveness.rs`, `control_failure.rs`, `control_gap.rs`, `control_reference.rs`, `control_testing_reference.rs`, `corrective_control.rs`, `detective_control.rs`, `preventive_control.rs`, `risk_control_mapping.rs`.

# Integration

```text
authorized case observation and independently verified control results
   ↓
controls module surface
   ↓
risk treatment review and individual owning services
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible controls module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ControlNotRun`, `TreatmentUnverified`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `case_id`, `control_edition`, `observation_id`, `treatment_ref`, `completion_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Control C1 has a review description but no effectiveness evidence; report pending effectiveness, not passed.

Apply [R04](../../RISK-ACCEPTANCE-171.md#r04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
