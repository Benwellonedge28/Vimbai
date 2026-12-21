# Ownership

This file owns the incremental aggregation contract for Risk `continuous_processing`. The planned target `src/continuous_processing/incremental_aggregation.rs` appears in the [pinned master](../../RISK-DESIGN.md) at pinned source line 1011.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Risk controls coordinate review and do not perform intrusive operations. Allegation, referral, remediation and proven effectiveness are distinct; unknown sampling cannot pass. For incremental aggregation, bind the continuous processing record to its stable scope, source edition and effective interval. A linked record cannot establish a downstream fact without independent evidence.

Update each qualified component once under exact stream identity and revision; a replacement records the previous component separately rather than adding both values.

# Integration

```text
authorized case observation and independently verified control results
   ↓
incremental aggregation
   ↓
risk treatment review and individual owning services
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible incremental aggregation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ControlNotRun`, `TreatmentUnverified`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `case_id`, `control_edition`, `observation_id`, `treatment_ref`, `completion_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Start qualified aggregate USD40 plus component C2 USD10. Apply C2 revision value USD15 twice; aggregate becomes USD55 and one revision remains accepted. A conflicting repeat leaves USD55 unchanged.

Original acceptance context: Apply [R04](../../RISK-ACCEPTANCE-171.md#r04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
