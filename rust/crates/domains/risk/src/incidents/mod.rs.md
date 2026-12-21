# Ownership

This file owns the incidents module surface contract for Risk `incidents`. The planned target `src/incidents/mod.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 812.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Risk controls coordinate review and do not perform intrusive operations. Allegation, referral, remediation and proven effectiveness are distinct; unknown sampling cannot pass. Expose the mapped local interfaces: `incident_reference.rs`, `loss_event_reference.rs`, `near_miss.rs`, `post_incident_assessment.rs`, `realized_loss_reference.rs`, `recovery_reference.rs`, `risk_materialization.rs`, `root_cause_reference.rs`. Importing the module commits nothing and changes no authority.

Incident references and financial impact records have independent evidence qualifications and do not imply causation.

# Integration

```text
authorized case observation and independently verified control results
   ↓
incidents module surface
   ↓
risk treatment review and individual owning services
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible incidents module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ControlNotRun`, `TreatmentUnverified`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `case_id`, `control_edition`, `observation_id`, `treatment_ref`, `completion_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two loss observations of USD3 and USD4 link to separate incident references; preserve both without inferring root-cause attribution.

Apply [R04](../../RISK-ACCEPTANCE-171.md#r04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
