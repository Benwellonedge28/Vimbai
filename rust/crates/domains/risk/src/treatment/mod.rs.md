# Ownership

This file owns the treatment module surface contract for Risk `treatment`. The planned target `src/treatment/mod.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 795.

Exact planned location: [pinned master](../../RISK-DESIGN.md) line 795; design only, not implementation or execution evidence.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Risk controls coordinate review and do not perform intrusive operations. Allegation, referral, remediation and proven effectiveness are distinct; unknown sampling cannot pass. Expose the mapped local interfaces: `risk_acceptance.rs`, `risk_avoidance.rs`, `risk_reduction.rs`, `risk_sharing.rs`, `risk_transfer.rs`, `treatment_benefit.rs`, `treatment_cost.rs`, `treatment_deadline.rs`, `treatment_effectiveness.rs`, `treatment_option.rs`, `treatment_owner.rs`, `treatment_plan.rs`, `treatment_priority.rs`, `treatment_progress.rs`. Importing the module commits nothing and changes no authority.

Reconciliation rule: Treatment record separates proposed action, independently observed completion and qualified result. Exact direct child contracts: `risk_acceptance.rs`, `risk_avoidance.rs`, `risk_reduction.rs`, `risk_sharing.rs`, `risk_transfer.rs`, `treatment_benefit.rs`, `treatment_cost.rs`, `treatment_deadline.rs`, `treatment_effectiveness.rs`, `treatment_option.rs`, `treatment_owner.rs`, `treatment_plan.rs`, `treatment_priority.rs`, `treatment_progress.rs`.

# Integration

```text
authorized case observation and independently verified control results
   ↓
treatment module surface
   ↓
risk treatment review and individual owning services
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible treatment module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ControlNotRun`, `TreatmentUnverified`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `case_id`, `control_edition`, `observation_id`, `treatment_ref`, `completion_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Proposal T1 with completion status but no effectiveness evidence remains effectiveness pending.

Apply [R04](../../RISK-ACCEPTANCE-171.md#r04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
