# Ownership

This file owns the indicators module surface contract for Risk `indicators`. The planned target `src/indicators/mod.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 823.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Risk controls coordinate review and do not perform intrusive operations. Allegation, referral, remediation and proven effectiveness are distinct; unknown sampling cannot pass. Expose the mapped local interfaces: `indicator_breach.rs`, `indicator_definition.rs`, `indicator_direction.rs`, `indicator_history.rs`, `indicator_observation.rs`, `indicator_threshold.rs`, `indicator_trend.rs`, `key_control_indicator.rs`, `key_risk_indicator.rs`. Importing the module commits nothing and changes no authority.

Indicator history retains units and source editions separately from supplied threshold classifications.

# Integration

```text
authorized case observation and independently verified control results
   ↓
indicators module surface
   ↓
risk treatment review and individual owning services
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible indicators module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ControlNotRun`, `TreatmentUnverified`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `case_id`, `control_edition`, `observation_id`, `treatment_ref`, `completion_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Observation 20 units links threshold version T2; earlier T1 label remains historical rather than being rewritten.

Apply [R04](../../RISK-ACCEPTANCE-171.md#r04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
